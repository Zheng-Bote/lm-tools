//! Zugriff auf Hugging Face: Dateiliste und Download.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use ureq::Agent;

#[derive(Debug, thiserror::Error)]
pub enum HubError {
    #[error("{url}: {source}")]
    Http {
        url: String,
        source: Box<ureq::Error>,
    },
    #[error("Download abgebrochen, der nächste Aufruf setzt ihn fort: {0}")]
    Interrupted(io::Error),
    #[error("{path}: {source}")]
    File { path: PathBuf, source: io::Error },
    #[error("{0} wird gerade schon heruntergeladen")]
    Busy(PathBuf),
    #[error("{0} existiert, hat aber einen anderen Inhalt; bitte prüfen und selbst entfernen")]
    Different(PathBuf),
    #[error("{0}: der Server antwortet auf das Fortsetzen mit einem falschen Bereich")]
    WrongRange(String),
    #[error("Prüfsumme von {0} stimmt nicht, die Teildatei wurde verworfen")]
    Checksum(String),
}

/// Eine Datei im Repository.
#[derive(Debug, Clone)]
pub struct RemoteFile {
    pub name: String,
    pub size: u64,
    sha256: String,
}

#[derive(Deserialize)]
struct TreeEntry {
    path: String,
    size: u64,
    lfs: Option<Lfs>,
}

#[derive(Deserialize)]
struct Lfs {
    oid: String,
}

pub struct Hub {
    base: String,
    agent: Agent,
}

impl Hub {
    pub fn new() -> Self {
        Self::with_base("https://huggingface.co", true)
    }

    fn with_base(base: &str, https_only: bool) -> Self {
        let config = Agent::config_builder()
            .https_only(https_only)
            .timeout_resolve(Some(Duration::from_secs(20)))
            .timeout_send_request(Some(Duration::from_secs(20)))
            .timeout_connect(Some(Duration::from_secs(20)))
            // Je Lesevorgang, nicht insgesamt: Große Modelle dauern lange.
            .timeout_per_read(Some(Duration::from_secs(60)))
            .build();
        Self {
            base: base.to_owned(),
            agent: config.into(),
        }
    }

    /// Die GGUF-Dateien im Hauptverzeichnis des Repositorys.
    pub fn files(&self, repository: &str) -> Result<Vec<RemoteFile>, HubError> {
        let url = format!("{}/api/models/{repository}/tree/main", self.base);
        let error = |source| HubError::Http {
            url: url.clone(),
            source: Box::new(source),
        };
        let entries: Vec<TreeEntry> = self
            .agent
            .get(&url)
            .call()
            .map_err(error)?
            .body_mut()
            .read_json()
            .map_err(error)?;
        Ok(entries
            .into_iter()
            .filter(|entry| is_safe_name(&entry.path))
            .filter_map(|entry| {
                Some(RemoteFile {
                    name: entry.path,
                    size: entry.size,
                    // Ohne Prüfsumme wird nichts geladen.
                    sha256: entry.lfs?.oid,
                })
            })
            .collect())
    }

    /// Lädt die Datei in das Verzeichnis. `false`, wenn sie schon vollständig da ist.
    pub fn download(
        &self,
        repository: &str,
        file: &RemoteFile,
        dir: &Path,
        progress: &mut dyn FnMut(u64),
    ) -> Result<bool, HubError> {
        let target = dir.join(&file.name);
        let part = dir.join(format!("{}.part", file.name));
        let at = |path: &Path| {
            let path = path.to_path_buf();
            move |source| HubError::File { path, source }
        };
        // `symlink_metadata` findet auch kaputte Links, die `rename` ersetzen würde.
        if fs::symlink_metadata(&target).is_ok() {
            return check_existing(target, file);
        }

        let mut output = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&part)
            .map_err(at(&part))?;
        match output.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => return Err(HubError::Busy(target)),
            // Manche Netzlaufwerke kennen keine Sperren.
            Err(fs::TryLockError::Error(_)) => {}
        }
        let present = output.metadata().map_err(at(&part))?.len();
        if present > file.size {
            output.set_len(0).map_err(at(&part))?;
        }
        if present != file.size && file.size > 0 {
            self.fetch(repository, file, &mut output, &part, progress)?;
        }
        output.sync_all().map_err(at(&part))?;
        if hash(&part).map_err(at(&part))? != file.sha256 {
            fs::remove_file(&part).map_err(at(&part))?;
            return Err(HubError::Checksum(file.name.clone()));
        }
        // Inzwischen kann ein anderer Lauf fertig geworden sein.
        if fs::symlink_metadata(&target).is_ok() {
            fs::remove_file(&part).map_err(at(&part))?;
            return check_existing(target, file);
        }
        fs::rename(&part, &target).map_err(at(&target))?;
        Ok(true)
    }

    fn fetch(
        &self,
        repository: &str,
        file: &RemoteFile,
        output: &mut File,
        part: &Path,
        progress: &mut dyn FnMut(u64),
    ) -> Result<(), HubError> {
        let at_part = |source| HubError::File {
            path: part.to_path_buf(),
            source,
        };
        let url = format!("{}/{repository}/resolve/main/{}", self.base, file.name);
        let http = |source| HubError::Http {
            url: url.clone(),
            source: Box::new(source),
        };
        let mut done = output.metadata().map_err(at_part)?.len();
        let resumed = if done > 0 {
            let range = format!("bytes={done}-");
            match self.agent.get(&url).header("Range", range).call() {
                Ok(response) => Some(response),
                // Der Bereich passt nicht mehr zur Datei: von vorn.
                Err(ureq::Error::StatusCode(416)) => None,
                Err(source) => return Err(http(source)),
            }
        } else {
            None
        };
        let mut response = match resumed {
            Some(response) if response.status().as_u16() == 206 => {
                let range = response
                    .headers()
                    .get("content-range")
                    .and_then(|value| value.to_str().ok());
                if !range.is_some_and(|range| continues_at(range, done, file.size)) {
                    // Die Teildatei bleibt erhalten, sie ist ja in Ordnung.
                    return Err(HubError::WrongRange(file.name.clone()));
                }
                response
            }
            other => {
                output.set_len(0).map_err(at_part)?;
                done = 0;
                match other {
                    // Der Server kennt keine Bereiche und beginnt von selbst von vorn.
                    Some(response) => response,
                    None => self.agent.get(&url).call().map_err(http)?,
                }
            }
        };
        // Ein Byte mehr als erwartet genügt, damit die Prüfsumme scheitert.
        let mut body = response
            .body_mut()
            .as_reader()
            .take(file.size.saturating_sub(done).saturating_add(1));
        let mut buffer = vec![0; 1024 * 1024];
        progress(done);
        loop {
            let read = body.read(&mut buffer).map_err(HubError::Interrupted)?;
            if read == 0 {
                break;
            }
            output.write_all(&buffer[..read]).map_err(at_part)?;
            done += read as u64;
            progress(done);
        }
        if done < file.size {
            return Err(HubError::Interrupted(io::ErrorKind::UnexpectedEof.into()));
        }
        Ok(())
    }
}

/// Eine vorhandene Datei ist entweder die richtige oder bleibt unberührt.
fn check_existing(target: PathBuf, file: &RemoteFile) -> Result<bool, HubError> {
    let same = fs::metadata(&target).is_ok_and(|m| m.is_file() && m.len() == file.size)
        && hash(&target).is_ok_and(|sum| sum == file.sha256);
    if same {
        Ok(false)
    } else {
        Err(HubError::Different(target))
    }
}

/// Prüft `bytes <start>-<ende>/<gesamt>`.
fn continues_at(range: &str, start: u64, size: u64) -> bool {
    let parse = || {
        let (span, total) = range.trim().strip_prefix("bytes ")?.split_once('/')?;
        let (first, _) = span.split_once('-')?;
        Some((first.parse::<u64>().ok()?, total.to_owned()))
    };
    parse()
        .is_some_and(|(first, total)| first == start && (total == "*" || total.parse() == Ok(size)))
}

/// Nur einfache Dateinamen; der Server bestimmt sonst, wohin geschrieben wird.
fn is_safe_name(name: &str) -> bool {
    name.to_lowercase().ends_with(".gguf")
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn hash(path: &Path) -> io::Result<String> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1024 * 1024];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead as _;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    const CONTENT: &[u8] = b"0123456789abcdef";
    const REPOSITORY: &str = "org/repo";

    /// Wie der Testserver mit Range-Angaben umgeht.
    #[derive(Clone, Copy, PartialEq)]
    enum Ranges {
        Supported,
        Ignored,
        Refused,
        Wrong,
    }

    /// Kleiner Server, der `CONTENT` liefert und die Range-Angaben notiert.
    fn server(ranges: Ranges) -> (Hub, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut start = 0;
                let mut path = String::new();
                for line in BufReader::new(stream.try_clone().unwrap()).lines() {
                    let line = line.unwrap();
                    if line.starts_with("GET ") {
                        path = line.clone();
                    }
                    if let Some(range) = line.to_lowercase().strip_prefix("range: bytes=") {
                        log.lock().unwrap().push(range.to_owned());
                        if ranges != Ranges::Ignored {
                            start = range.trim_end_matches('-').parse().unwrap();
                        }
                    }
                    if line.is_empty() {
                        break;
                    }
                }
                let tree = format!(
                    r#"[{{"path":"a.gguf","size":16,"lfs":{{"oid":"{}"}}}},
                        {{"path":"../b.gguf","size":1,"lfs":{{"oid":"x"}}}},
                        {{"path":"README.md","size":1}}]"#,
                    sha(CONTENT)
                );
                let body = if path.contains("/api/") {
                    tree.as_bytes()
                } else {
                    &CONTENT[start..]
                };
                let (status, body) = match ranges {
                    _ if start == 0 => ("200 OK".to_owned(), body),
                    Ranges::Refused => ("416 Range Not Satisfiable".to_owned(), &body[..0]),
                    _ => {
                        let first = if ranges == Ranges::Wrong { 0 } else { start };
                        (
                            format!("206 Partial\r\nContent-Range: bytes {first}-15/16"),
                            body,
                        )
                    }
                };
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .unwrap();
                stream.write_all(body).unwrap();
            }
        });
        (Hub::with_base(&base, false), seen)
    }

    fn sha(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn load(hub: &Hub, file: &RemoteFile, dir: &Path) -> Result<bool, HubError> {
        hub.download(REPOSITORY, file, dir, &mut |_| {})
    }

    #[test]
    fn downloads_verifies_and_recognizes_existing_files() {
        let (hub, _) = server(Ranges::Supported);
        let dir = tempfile::tempdir().unwrap();
        let files = hub.files(REPOSITORY).unwrap();
        assert_eq!(files.len(), 1, "{files:?}");
        assert!(load(&hub, &files[0], dir.path()).unwrap());
        assert_eq!(fs::read(dir.path().join("a.gguf")).unwrap(), CONTENT);
        assert!(!dir.path().join("a.gguf.part").exists());
        assert!(!load(&hub, &files[0], dir.path()).unwrap());
    }

    #[test]
    fn resumes_partial_downloads() {
        for ranges in [Ranges::Supported, Ranges::Ignored, Ranges::Refused] {
            let (hub, seen) = server(ranges);
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join("a.gguf.part"), &CONTENT[..6]).unwrap();
            let file = hub.files(REPOSITORY).unwrap().remove(0);
            assert!(load(&hub, &file, dir.path()).unwrap());
            assert_eq!(fs::read(dir.path().join("a.gguf")).unwrap(), CONTENT);
            assert_eq!(*seen.lock().unwrap(), ["6-"]);
        }
    }

    #[test]
    fn wrong_range_keeps_the_partial_file() {
        let (hub, _) = server(Ranges::Wrong);
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("a.gguf.part");
        fs::write(&part, &CONTENT[..6]).unwrap();
        let file = hub.files(REPOSITORY).unwrap().remove(0);
        let error = load(&hub, &file, dir.path()).unwrap_err();
        assert!(matches!(error, HubError::WrongRange(_)), "{error}");
        assert_eq!(fs::read(part).unwrap(), &CONTENT[..6]);
    }

    #[test]
    fn rejects_wrong_content() {
        let (hub, _) = server(Ranges::Supported);
        let dir = tempfile::tempdir().unwrap();
        let mut file = hub.files(REPOSITORY).unwrap().remove(0);
        file.sha256 = sha(b"anders");
        let error = load(&hub, &file, dir.path()).unwrap_err();
        assert!(matches!(error, HubError::Checksum(_)), "{error}");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn never_overwrites_a_different_file() {
        let (hub, _) = server(Ranges::Supported);
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.gguf"), "eigenes").unwrap();
        let file = hub.files(REPOSITORY).unwrap().remove(0);
        let error = load(&hub, &file, dir.path()).unwrap_err();
        assert!(matches!(error, HubError::Different(_)), "{error}");
        assert_eq!(fs::read(dir.path().join("a.gguf")).unwrap(), b"eigenes");
    }

    #[test]
    fn unsafe_names_are_ignored() {
        for name in ["../x.gguf", "a/b.gguf", ".x.gguf", "x.txt", "a\\b.gguf", ""] {
            assert!(!is_safe_name(name), "{name}");
        }
        assert!(is_safe_name("Qwen3-1.7B-Q8_0.gguf"));
    }
}
