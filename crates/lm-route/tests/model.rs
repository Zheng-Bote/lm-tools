//! Läufe mit echtem Modell, brauchen `LM_MODELS_DIR`.

use serde_json::Value;
use std::io::Write as _;
use std::process::{Command, Stdio};

#[test]
#[ignore = "braucht LM_MODELS_DIR"]
fn typical_prompts_find_their_route() {
    let mut wrong = Vec::new();
    for (prompt, expected) in [
        (
            "Entwirf die Architektur für ein verteiltes Logging-System und wäge Kafka gegen NATS ab.",
            "architecture",
        ),
        (
            "Benenne die Variable tmp in parse.rs in buffer um.",
            "code-simple",
        ),
        (
            "Fix the race condition in the connection pool that shows up under load.",
            "code-complex",
        ),
        (
            "Schreib ein Bash-Skript, das alte Backups nach 30 Tagen löscht.",
            "scripting",
        ),
        ("Führe cargo test aus und zeig mir die Ausgabe.", "shell"),
        (
            "Bitte prüfe diesen Diff auf Fehler, aber ändere nichts.",
            "review",
        ),
        ("Übersetze diesen Absatz ins Englische.", "text"),
        ("Was ist der Unterschied zwischen TCP und UDP?", "question"),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_lm-route"))
            .args(["route", "--json"])
            .env_remove("LM_ROUTES")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(prompt.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        let route = value["data"]["route"].as_str().unwrap().to_owned();
        println!("{route:<14} {prompt}");
        if route != expected {
            wrong.push((prompt, expected, route));
        }
    }
    // Einzelne Grenzfälle darf das Modell anders sehen.
    assert!(wrong.len() <= 1, "{wrong:#?}");
}

#[test]
#[ignore = "braucht LM_MODELS_DIR"]
fn explain_returns_confidence_and_reason() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lm-route"))
        .args(["route", "--explain", "--json"])
        .env_remove("LM_ROUTES")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"F\xc3\xbchre cargo test aus und zeig mir die Ausgabe.")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    println!("{value:#}");
    assert_eq!(value["status"], "ok");
    assert_eq!(value["data"]["route"], "shell");
    assert_eq!(value["data"]["source"], "model");
    assert!(matches!(
        value["data"]["confidence"].as_str(),
        Some("high" | "medium" | "low")
    ));
    assert!(!value["data"]["reason"].as_str().unwrap().is_empty());
}
