//! Kleiner Proxy zwischen Chromium und dem Netz.
//!
//! Chromium löst Namen selbst auf und folgt Weiterleitungen, ohne zu fragen. Weil
//! alle seine Anfragen hier durchmüssen, wird jede Adresse unmittelbar vor der
//! Verbindung geprüft, auch die von Skripten und eingebetteten Inhalten.

use crate::address::Policy;
use std::collections::HashSet;
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWriteExt as _, copy, copy_bidirectional, sink};
use tokio::net::{TcpListener, TcpStream, lookup_host};
use tokio::time::timeout;
use url::Url;

const MAX_HEAD: usize = 64 * 1024;
/// Gilt je für Namensauflösung und Verbindungsaufbau.
const CONNECT_LIMIT: Duration = Duration::from_secs(10);

pub struct Proxy {
    pub address: SocketAddr,
    blocked: Arc<Mutex<HashSet<String>>>,
}

impl Proxy {
    /// Läuft, bis die Laufzeitumgebung endet.
    pub async fn start(allowed: Policy) -> io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let blocked = Arc::new(Mutex::new(HashSet::new()));
        let log = Arc::clone(&blocked);
        tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                let log = Arc::clone(&log);
                tokio::spawn(async move {
                    // Abgebrochene Verbindungen sind beim Surfen normal.
                    let _ = serve(client, allowed, &log).await;
                });
            }
        });
        Ok(Self { address, blocked })
    }

    /// Ob eine Anfrage an diesen Rechner abgewiesen wurde.
    pub fn has_blocked(&self, host: &str) -> bool {
        self.blocked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(host)
    }
}

struct Target {
    host: String,
    port: u16,
    /// Nur bei unverschlüsselten Anfragen; bei `CONNECT` folgt ein Tunnel.
    request: Option<Request>,
}

struct Request {
    head: Vec<u8>,
    body: u64,
}

async fn serve(
    mut client: TcpStream,
    allowed: Policy,
    blocked: &Mutex<HashSet<String>>,
) -> io::Result<()> {
    let mut buffer = Vec::new();
    let Some(end) = read_head(&mut client, &mut buffer).await? else {
        return Ok(());
    };
    let Some(target) = parse(&buffer[..end]) else {
        return refuse(&mut client, "400 Bad Request").await;
    };
    let host = target.host.trim_matches(['[', ']']);
    let found = timeout(CONNECT_LIMIT, lookup_host((host, target.port))).await;
    let Ok(Ok(addresses)) = found else {
        return refuse(&mut client, "502 Bad Gateway").await;
    };
    let addresses: Vec<SocketAddr> = addresses.collect();
    if !addresses.iter().all(|address| allowed(address.ip())) {
        blocked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(target.host.clone());
        return refuse(&mut client, "403 Forbidden").await;
    }
    let connected = timeout(CONNECT_LIMIT, TcpStream::connect(addresses.as_slice())).await;
    let Ok(Ok(mut server)) = connected else {
        return refuse(&mut client, "502 Bad Gateway").await;
    };
    let rest = &buffer[end..];
    if let Some(request) = target.request {
        return forward(&mut client, &mut server, &request, rest).await;
    }
    client
        .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
        .await?;
    server.write_all(rest).await?;
    copy_bidirectional(&mut client, &mut server).await?;
    Ok(())
}

/// Reicht genau eine Anfrage und ihre Antwort durch. Die nächste kann einem
/// anderen Rechner gelten und braucht eine neue, wieder geprüfte Verbindung.
async fn forward(
    client: &mut TcpStream,
    server: &mut TcpStream,
    request: &Request,
    rest: &[u8],
) -> io::Result<()> {
    let (client_read, mut client_write) = client.split();
    let (mut server_read, mut server_write) = server.split();
    let upload = async {
        server_write.write_all(&request.head).await?;
        let mut input = rest.chain(client_read);
        copy(&mut (&mut input).take(request.body), &mut server_write).await?;
        // Alles Weitere verwerfen. Ungelesen würde es die Verbindung beim Schließen abbrechen.
        copy(&mut input, &mut sink()).await?;
        std::future::pending::<io::Result<()>>().await
    };
    let download = async {
        let mut buffer = Vec::new();
        while let Some(end) = read_head(&mut server_read, &mut buffer).await? {
            let head: Vec<u8> = buffer.drain(..end).collect();
            let interim = head
                .split(|byte| *byte == b' ')
                .nth(1)
                .is_some_and(|code| code.starts_with(b"1"));
            if interim {
                continue;
            }
            // Auch wenn der Server die Verbindung offen hält, soll Chromium sie nicht weiternutzen.
            client_write.write_all(&closing(&head, None)).await?;
            client_write.write_all(&buffer).await?;
            copy(&mut server_read, &mut client_write).await?;
            break;
        }
        client_write.shutdown().await
    };
    tokio::select! {
        result = upload => result,
        result = download => result,
    }
}

/// Liest bis zum Ende des Kopfes und liefert dessen Länge; `None`, wenn keiner kommt.
async fn read_head(
    stream: &mut (impl AsyncRead + Unpin),
    buffer: &mut Vec<u8>,
) -> io::Result<Option<usize>> {
    loop {
        if let Some(end) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
            return Ok(Some(end + 4));
        }
        if buffer.len() > MAX_HEAD || stream.read_buf(buffer).await? == 0 {
            return Ok(None);
        }
    }
}

async fn refuse(client: &mut TcpStream, status: &str) -> io::Result<()> {
    let answer = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    client.write_all(answer.as_bytes()).await?;
    client.shutdown().await
}

fn parse(head: &[u8]) -> Option<Target> {
    let text = String::from_utf8_lossy(head);
    let mut lines = text.trim_end().split("\r\n");
    let mut request = lines.next()?.split(' ');
    let (method, uri, version) = (request.next()?, request.next()?, request.next()?);
    if method == "CONNECT" {
        let (host, port) = uri.rsplit_once(':')?;
        return Some(Target {
            host: host.to_owned(),
            port: port.parse().ok()?,
            request: None,
        });
    }
    let url = Url::parse(uri).ok().filter(|url| url.scheme() == "http")?;
    let mut body = 0;
    for line in lines {
        let (name, value) = line.split_once(':')?;
        if name.eq_ignore_ascii_case("content-length") {
            body = value.trim().parse().ok()?;
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            // Browser senden über HTTP/1.1 keine Körper unbekannter Länge.
            return None;
        }
    }
    let query = url
        .query()
        .map_or(String::new(), |query| format!("?{query}"));
    let first = format!("{method} {}{query} {version}", url.path());
    Some(Target {
        host: url.host_str()?.to_owned(),
        port: url.port_or_known_default()?,
        request: Some(Request {
            head: closing(head, Some(&first)),
            body,
        }),
    })
}

/// Kopf mit `Connection: close` statt der bisherigen Angaben zur Verbindung.
/// Arbeitet auf Bytes, weil Kopfzeilen nicht immer UTF-8 sind.
fn closing(head: &[u8], first: Option<&str>) -> Vec<u8> {
    let mut lines = head
        .split(|byte| *byte == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .filter(|line| !line.is_empty());
    let original = lines.next().unwrap_or_default();
    let mut result = first.map_or(original, str::as_bytes).to_vec();
    for line in lines {
        let name = line.split(|byte| *byte == b':').next().unwrap_or_default();
        let name = String::from_utf8_lossy(name).trim().to_lowercase();
        if !matches!(name.as_str(), "connection" | "keep-alive") && !name.starts_with("proxy-") {
            result.extend_from_slice(b"\r\n");
            result.extend_from_slice(line);
        }
    }
    result.extend_from_slice(b"\r\nConnection: close\r\n\r\n");
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::address::is_public;

    async fn send(proxy: &Proxy, request: &str) -> String {
        let mut stream = TcpStream::connect(proxy.address).await.unwrap();
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).await.unwrap();
        answer
    }

    fn block_on(future: impl Future<Output = ()>) {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap()
            .block_on(future);
    }

    #[test]
    fn local_targets_are_refused_without_connecting() {
        block_on(async {
            let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = server.local_addr().unwrap().port();
            let proxy = Proxy::start(is_public).await.unwrap();
            for request in [
                format!("GET http://127.0.0.1:{port}/ HTTP/1.1\r\n\r\n"),
                format!("GET http://localhost:{port}/ HTTP/1.1\r\n\r\n"),
                format!("CONNECT 127.0.0.1:{port} HTTP/1.1\r\n\r\n"),
                format!("CONNECT [::1]:{port} HTTP/1.1\r\n\r\n"),
            ] {
                let answer = send(&proxy, &request).await;
                assert!(answer.starts_with("HTTP/1.1 403"), "{request}{answer}");
            }
            assert!(proxy.has_blocked("127.0.0.1") && proxy.has_blocked("[::1]"));
            assert!(!proxy.has_blocked("example.com"));
            let hit = timeout(Duration::from_millis(100), server.accept()).await;
            assert!(hit.is_err());
        });
    }

    #[test]
    fn only_one_request_passes_per_connection() {
        block_on(async {
            let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = server.local_addr().unwrap().port();
            let proxy = Proxy::start(|_| true).await.unwrap();
            let seen = tokio::spawn(async move {
                let (mut stream, _) = server.accept().await.unwrap();
                let mut request = vec![0; 1024];
                let mut read = 0;
                // Was in dieser Zeit nicht ankommt, wurde nicht durchgereicht.
                while let Ok(Ok(more @ 1..)) = timeout(
                    Duration::from_millis(200),
                    stream.read(&mut request[read..]),
                )
                .await
                {
                    read += more;
                }
                stream
                    .write_all(
                        b"HTTP/1.1 200 OK\r\nConnection: keep-alive\r\nContent-Length: 2\r\n\r\nok",
                    )
                    .await
                    .unwrap();
                String::from_utf8_lossy(&request[..read]).into_owned()
            });
            let base = format!("http://127.0.0.1:{port}");
            let request = format!(
                "POST {base}/a?b=c HTTP/1.1\r\nHost: x\r\nProxy-Connection: keep-alive\r\n\
                 Content-Length: 3\r\n\r\nabcGET http://127.0.0.1/geheim HTTP/1.1\r\n\r\n"
            );
            assert_eq!(
                send(&proxy, &request).await,
                "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
            );
            assert_eq!(
                seen.await.unwrap(),
                "POST /a?b=c HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc"
            );
        });
    }
}
