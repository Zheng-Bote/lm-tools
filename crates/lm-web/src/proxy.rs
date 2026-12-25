//! Kleiner Proxy zwischen Chromium und dem Netz.
//!
//! Chromium löst Namen selbst auf und folgt Weiterleitungen, ohne zu fragen. Weil
//! alle seine Anfragen hier durchmüssen, wird jede Adresse unmittelbar vor der
//! Verbindung geprüft, auch die von Skripten und eingebetteten Inhalten.

use crate::address::Policy;
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, copy_bidirectional};
use tokio::net::{TcpListener, TcpStream, lookup_host};
use tokio::time::timeout;
use url::Url;

const MAX_HEAD: usize = 64 * 1024;
const CONNECT_LIMIT: Duration = Duration::from_secs(10);

pub struct Proxy {
    pub address: SocketAddr,
    blocked: Arc<Mutex<Vec<String>>>,
}

impl Proxy {
    /// Läuft, bis die Laufzeitumgebung endet.
    pub async fn start(allowed: Policy) -> io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let blocked = Arc::new(Mutex::new(Vec::new()));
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

    /// Der zuerst gesperrte Rechnername.
    pub fn first_blocked(&self) -> Option<String> {
        self.blocked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .first()
            .cloned()
    }
}

struct Target {
    host: String,
    port: u16,
    /// Umgeschriebener Kopf für unverschlüsselte Anfragen; bei `CONNECT` leer.
    head: Option<String>,
}

async fn serve(
    mut client: TcpStream,
    allowed: Policy,
    blocked: &Mutex<Vec<String>>,
) -> io::Result<()> {
    let mut buffer = Vec::new();
    let end = loop {
        if let Some(end) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
            break end + 4;
        }
        if buffer.len() > MAX_HEAD || client.read_buf(&mut buffer).await? == 0 {
            return Ok(());
        }
    };
    let head = String::from_utf8_lossy(&buffer[..end]).into_owned();
    let Some(target) = parse(&head) else {
        return refuse(&mut client, "400 Bad Request").await;
    };
    let host = target.host.trim_matches(['[', ']']);
    let addresses: Vec<SocketAddr> = match lookup_host((host, target.port)).await {
        Ok(addresses) => addresses.collect(),
        Err(_) => return refuse(&mut client, "502 Bad Gateway").await,
    };
    if !addresses.iter().all(|address| allowed(address.ip())) {
        blocked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(target.host);
        return refuse(&mut client, "403 Forbidden").await;
    }
    let connected = timeout(CONNECT_LIMIT, TcpStream::connect(addresses.as_slice())).await;
    let Ok(Ok(mut server)) = connected else {
        return refuse(&mut client, "502 Bad Gateway").await;
    };
    match target.head {
        Some(head) => server.write_all(head.as_bytes()).await?,
        None => {
            client
                .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                .await?;
        }
    }
    server.write_all(&buffer[end..]).await?;
    copy_bidirectional(&mut client, &mut server).await?;
    Ok(())
}

async fn refuse(client: &mut TcpStream, status: &str) -> io::Result<()> {
    let answer = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    client.write_all(answer.as_bytes()).await?;
    client.shutdown().await
}

fn parse(head: &str) -> Option<Target> {
    let mut lines = head.trim_end().split("\r\n");
    let mut request = lines.next()?.split(' ');
    let (method, uri, version) = (request.next()?, request.next()?, request.next()?);
    if method == "CONNECT" {
        let (host, port) = uri.rsplit_once(':')?;
        return Some(Target {
            host: host.to_owned(),
            port: port.parse().ok()?,
            head: None,
        });
    }
    let url = Url::parse(uri).ok().filter(|url| url.scheme() == "http")?;
    let query = url
        .query()
        .map_or(String::new(), |query| format!("?{query}"));
    let mut head = format!("{method} {}{query} {version}\r\n", url.path());
    for line in lines {
        let name = line.split(':').next()?.trim().to_lowercase();
        if name != "connection" && !name.starts_with("proxy-") {
            head.push_str(line);
            head.push_str("\r\n");
        }
    }
    // Eine Verbindung je Anfrage: Die nächste kann einem anderen Rechner gelten.
    head.push_str("Connection: close\r\n\r\n");
    Some(Target {
        host: url.host_str()?.to_owned(),
        port: url.port_or_known_default()?,
        head: Some(head),
    })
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
            assert_eq!(proxy.first_blocked().as_deref(), Some("127.0.0.1"));
            let hit = timeout(Duration::from_millis(100), server.accept()).await;
            assert!(hit.is_err());
        });
    }

    #[test]
    fn allowed_requests_are_forwarded_in_origin_form() {
        block_on(async {
            let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = server.local_addr().unwrap().port();
            let proxy = Proxy::start(|_| true).await.unwrap();
            let seen = tokio::spawn(async move {
                let (mut stream, _) = server.accept().await.unwrap();
                let mut request = vec![0; 1024];
                let read = stream.read(&mut request).await.unwrap();
                refuse(&mut stream, "204 No Content").await.unwrap();
                String::from_utf8_lossy(&request[..read]).into_owned()
            });
            let request = format!(
                "GET http://127.0.0.1:{port}/a?b=c HTTP/1.1\r\nHost: x\r\nProxy-Connection: keep-alive\r\n\r\n"
            );
            assert!(send(&proxy, &request).await.starts_with("HTTP/1.1 204"));
            assert_eq!(
                seen.await.unwrap(),
                "GET /a?b=c HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n"
            );
        });
    }
}
