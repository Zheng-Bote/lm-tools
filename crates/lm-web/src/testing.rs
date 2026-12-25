//! Zwei Server auf diesem Rechner: 127.0.0.1 gilt als erlaubt, `[::1]` als gesperrt.

use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn only_v4(ip: IpAddr) -> bool {
    ip.is_ipv4()
}

/// Adresse des erlaubten Servers und Zähler der Anfragen an den gesperrten.
pub fn sites() -> (String, impl Fn() -> usize) {
    let blocked = TcpListener::bind("[::1]:0").unwrap();
    let target = format!("http://{}", blocked.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    serve(blocked, move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
        ("200 OK", String::new(), "<p>geheim</p>".to_owned())
    });

    let allowed = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", allowed.local_addr().unwrap());
    serve(allowed, move |path| match path {
        "/redirect" => (
            "302 Found",
            format!("Location: {target}/\r\n"),
            String::new(),
        ),
        "/script-redirect" => (
            "200 OK",
            String::new(),
            format!("<script>location.replace('{target}/')</script>"),
        ),
        "/tls-redirect" => (
            "302 Found",
            format!("Location: {}/\r\n", target.replace("http:", "https:")),
            String::new(),
        ),
        "/embedded-then-403" => (
            "200 OK",
            String::new(),
            format!(
                "<img src='{target}/bild'>
                 <script>setTimeout(() => location.replace('/verboten'), 200)</script>"
            ),
        ),
        "/verboten" => ("403 Forbidden", String::new(), "<p>gesperrt</p>".to_owned()),
        "/embedded" => (
            "200 OK",
            String::new(),
            format!(
                "<p id=p>Text</p><img src='{target}/bild'><iframe src='{target}/rahmen'></iframe>
                 <script>fetch('{target}/skript', {{mode: 'no-cors'}}).catch(() => {{}});
                 document.getElementById('p').textContent = 'skript lief';</script>"
            ),
        ),
        _ => ("404 Not Found", String::new(), String::new()),
    });
    (base, move || hits.load(Ordering::SeqCst))
}

fn serve(
    listener: TcpListener,
    answer: impl Fn(&str) -> (&'static str, String, String) + Send + Sync + 'static,
) {
    let answer = Arc::new(answer);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let answer = Arc::clone(&answer);
            thread::spawn(move || reply(stream.unwrap(), &*answer));
        }
    });
}

fn reply(mut stream: TcpStream, answer: &dyn Fn(&str) -> (&'static str, String, String)) {
    let mut path = String::new();
    for line in BufReader::new(stream.try_clone().unwrap()).lines() {
        let Ok(line) = line else { return };
        if line.is_empty() {
            break;
        }
        if let Some(rest) = line.strip_prefix("GET ") {
            path = rest.split(' ').next().unwrap_or_default().to_owned();
        }
    }
    // Chromium öffnet auch Verbindungen auf Vorrat, ohne etwas anzufragen.
    if path.is_empty() {
        return;
    }
    let (status, header, body) = answer(&path);
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\n{header}Content-Type: text/html\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
}
