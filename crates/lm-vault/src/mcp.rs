//! Kleiner MCP-Client (JSON-RPC 2.0 über stdio) für `md-mcp`.

use lm_cli::{ErrorCode, Failure};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{BufRead as _, BufReader, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::{Duration, Instant};

const PROTOCOL: &str = "2025-06-18";
/// So lange darf der Server nach dem Schließen der Eingabe noch laufen.
const SHUTDOWN: Duration = Duration::from_secs(2);

pub struct Client {
    program: PathBuf,
    child: Child,
    /// `None`, sobald die Verbindung geschlossen wird.
    stdin: Option<ChildStdin>,
    lines: Receiver<std::io::Result<String>>,
    /// Letzte Zeile, die der Server auf stderr geschrieben hat.
    complaint: Option<Receiver<Option<String>>>,
    timeout: Duration,
    next_id: u64,
}

fn external(message: impl std::fmt::Display) -> Failure {
    Failure::new(ErrorCode::External, message)
}

impl Client {
    /// Startet den Server und handelt die Verbindung aus.
    pub fn start(
        program: &Path,
        args: &[OsString],
        timeout: Duration,
        verbose: bool,
    ) -> Result<Self, Failure> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if verbose {
                Stdio::inherit()
            } else {
                Stdio::piped()
            })
            .spawn()
            .map_err(|e| external(format!("{} startet nicht: {e}", program.display())))?;

        let (sender, lines) = channel();
        if let Some(stdout) = child.stdout.take() {
            thread::spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    if sender.send(line).is_err() {
                        break;
                    }
                }
            });
        }
        let complaint = child.stderr.take().map(|stderr| {
            let (sender, receiver) = channel();
            thread::spawn(move || sender.send(last_line(stderr)));
            receiver
        });

        let mut client = Self {
            program: program.to_owned(),
            stdin: child.stdin.take(),
            child,
            lines,
            complaint,
            timeout,
            next_id: 1,
        };
        client.request(
            "initialize",
            &json!({
                "protocolVersion": PROTOCOL,
                "capabilities": {},
                "clientInfo": {
                    "name": env!("CARGO_PKG_NAME"),
                    "version": env!("CARGO_PKG_VERSION"),
                },
            }),
        )?;
        client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        Ok(client)
    }

    /// Ruft ein Werkzeug des Servers auf und liest dessen strukturiertes Ergebnis.
    pub fn call<T: DeserializeOwned>(
        &mut self,
        tool: &str,
        arguments: &Value,
    ) -> Result<T, Failure> {
        let mut result = self.request(
            "tools/call",
            &json!({ "name": tool, "arguments": arguments }),
        )?;
        if result["isError"] == true {
            let message = result["content"][0]["text"]
                .as_str()
                .unwrap_or("Fehler ohne Beschreibung");
            return Err(external(format!("{tool}: {message}")));
        }
        serde_json::from_value(result["structuredContent"].take())
            .map_err(|e| external(format!("{tool}: unerwartete Antwort: {e}")))
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, Failure> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        let deadline = Instant::now() + self.timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let line = match self.lines.recv_timeout(left) {
                Ok(line) => {
                    line.map_err(|e| external(format!("{}: {e}", self.program.display())))?
                }
                Err(RecvTimeoutError::Timeout) => {
                    return Err(external(format!(
                        "{} antwortet nicht innerhalb von {} s, siehe --timeout",
                        self.program.display(),
                        self.timeout.as_secs()
                    )));
                }
                Err(RecvTimeoutError::Disconnected) => return Err(self.ended()),
            };
            let mut message: Value = serde_json::from_str(&line).map_err(|e| {
                external(format!(
                    "{} antwortet nicht mit JSON-RPC: {e}",
                    self.program.display()
                ))
            })?;
            // Benachrichtigungen und Anfragen des Servers gehören nicht zur Antwort.
            if message["id"] != id || message.get("method").is_some() {
                continue;
            }
            if let Some(error) = message.get("error") {
                let text = error["message"].as_str().unwrap_or("unbekannter Fehler");
                return Err(external(format!("{method}: {text}")));
            }
            return Ok(message["result"].take());
        }
    }

    fn send(&mut self, message: &Value) -> Result<(), Failure> {
        let line = format!("{message}\n");
        let written = self.stdin.as_mut().map(|stdin| {
            stdin
                .write_all(line.as_bytes())
                .and_then(|()| stdin.flush())
        });
        match written {
            Some(Ok(())) => Ok(()),
            _ => Err(self.ended()),
        }
    }

    /// Der Server hat sich beendet; seine letzte Meldung nennt meist den Grund.
    fn ended(&mut self) -> Failure {
        let reason = self
            .complaint
            .take()
            .and_then(|receiver| receiver.recv_timeout(SHUTDOWN).ok().flatten())
            .unwrap_or_else(|| "keine Meldung".to_owned());
        external(format!(
            "{} hat sich beendet: {reason}",
            self.program.display()
        ))
    }
}

impl Drop for Client {
    /// Ohne Eingabe beendet sich der Server selbst, sonst wird er beendet.
    fn drop(&mut self) {
        self.stdin = None;
        let deadline = Instant::now() + SHUTDOWN;
        while Instant::now() < deadline {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn last_line(stream: impl Read) -> Option<String> {
    BufReader::new(stream)
        .split(b'\n')
        .map_while(Result::ok)
        .map(|line| String::from_utf8_lossy(&line).trim().to_owned())
        .filter(|line| !line.is_empty())
        .last()
}
