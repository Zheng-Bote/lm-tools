//! Lauf mit echtem Modell, braucht `LM_MODELS_DIR`.

use serde_json::Value;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;
use std::process::Command;

fn run(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_lm-web"))
        .args(args)
        .args(["--allow-local", "--json"])
        .output()
        .unwrap();
    let value = serde_json::from_slice(&output.stdout).unwrap();
    println!("{value:#}");
    value
}

#[test]
#[ignore = "braucht LM_MODELS_DIR"]
fn answers_come_from_the_page() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let request = BufReader::new(stream.try_clone().unwrap());
            for line in request.lines() {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            // Absichtlich falsch: Die Antwort muss von der Seite kommen, nicht aus dem Gedächtnis.
            let body = "# Eiffelturm\n\nDer Eiffelturm wurde im Jahr 1923 von Erna Muster entworfen. \
                        Er ist 77 Meter hoch und grün gestrichen.\n";
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/markdown; charset=utf-8\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    let known = run(&["ask", &url, "Wer hat den Eiffelturm entworfen?"]);
    assert!(known["data"]["answer"].as_str().unwrap().contains("Muster"));
    let missing = run(&["ask", &url, "Wie viele Aufzüge hat der Eiffelturm?"]);
    assert_eq!(missing["data"]["found"], false);
    let summary = run(&["summarize", &url]);
    assert!(!summary["data"]["summary"].as_str().unwrap().is_empty());
}
