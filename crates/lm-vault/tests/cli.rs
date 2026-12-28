//! Läuft gegen `fake-md-mcp.sh`, ohne Vault und ohne Ollama.
#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::process::{Command, Output};

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-md-mcp.sh");

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lm-vault"))
        .env_remove("LM_VAULT")
        .args(["--server", SERVER])
        .args(args)
        .output()
        .unwrap()
}

fn json(args: &[&str]) -> (Value, i32) {
    let output = run(&[args, &["--json"]].concat());
    let value = serde_json::from_slice(&output.stdout).unwrap();
    (value, output.status.code().unwrap())
}

#[test]
fn search_lists_results_without_loading() {
    let (value, code) = json(&["search", "fazit"]);
    assert_eq!(code, 0);
    assert_eq!(value["command"], "search");
    assert_eq!(value["data"]["results"].as_array().unwrap().len(), 2);
    assert_eq!(value["data"]["chapters"], Value::Null);

    let (value, _) = json(&["search", "fazit", "--limit", "1"]);
    assert_eq!(value["data"]["results"].as_array().unwrap().len(), 1);
}

#[test]
fn chapters_go_to_stdout_in_order() {
    let output = run(&["search", "fazit", "--chapters"]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text,
        "# Search results: fazit\n\
         \n---\n\n> Hit 1: Buch (`/v/Buch.md`)\n\n### Summary\n\nDas zweite Fazit steht dort\n\
         \n---\n\n> Hit 2: Notiz (`/v/Notiz.md`)\n\nNur eine kurze Notiz\n"
    );
}

#[test]
fn retrieve_passes_the_scope_and_reports_omissions() {
    let args = [
        "retrieve",
        "fazit?",
        "--scope-path",
        "docs/**",
        "--scope-tag",
        "ddd",
    ];
    let (value, code) = json(&[&args[..], &["--chapters"]].concat());
    assert_eq!(code, 0, "{value}");
    let chapters = value["data"]["chapters"].as_array().unwrap();
    assert_eq!(chapters.len(), 1);
    assert_eq!(chapters[0]["result"], 2);
    assert_eq!(
        chapters[0]["content"],
        "## Zwei\n\nText zwei\n\n### Summary\n\nDas zweite Fazit steht dort"
    );
    // Treffer 1 nennt kein Kapitel, Treffer 3 steckt schon in Treffer 2.
    assert_eq!(value["warnings"].as_array().unwrap().len(), 2);

    let (value, _) = json(&[&args[..], &["--limit", "2"]].concat());
    assert_eq!(value["data"]["results"].as_array().unwrap().len(), 2);

    let (value, _) = json(&[&args[..], &["--chapters", "--max-chars", "20"]].concat());
    let chapters = value["data"]["chapters"].as_array().unwrap();
    assert_eq!(chapters[0]["content"], "## Zwei\n\nText zwei");
    assert_eq!(chapters.len(), 2);
    // Ohne Unterkapitel passt Treffer 2, Treffer 3 lässt sich nicht verkleinern.
    let warnings = value["warnings"].to_string();
    assert!(warnings.contains("loaded without its subsections"));
    assert!(warnings.contains("characters without another heading"));
}

#[test]
fn output_is_saved_and_never_overwritten_silently() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("ergebnis.md");
    let path = file.to_str().unwrap();

    let (value, code) = json(&["search", "fazit", "--output", path]);
    assert_eq!((code, value["data"]["output"].as_str()), (0, Some(path)));
    let saved = fs::read_to_string(&file).unwrap();
    assert!(saved.contains("Das zweite Fazit") && saved.contains("Nur eine kurze Notiz"));

    fs::write(&file, "eigener Text").unwrap();
    assert_eq!(json(&["search", "fazit", "--output", path]).1, 3);
    assert_eq!(fs::read_to_string(&file).unwrap(), "eigener Text");
    assert_eq!(
        json(&["search", "nichts", "--output", path, "--force"]).1,
        0
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), "eigener Text");
    assert_eq!(json(&["search", "fazit", "--output", path, "--force"]).1, 0);
    assert_eq!(fs::read_to_string(&file).unwrap(), saved);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn invalid_targets_are_rejected() {
    assert_eq!(json(&["search", "fazit", "--output", "ergebnis.txt"]).1, 2);
    assert_eq!(
        json(&["search", "fazit", "--output", "/gibt/es/nicht/a.md"]).1,
        3
    );
    assert_eq!(json(&["search", " "]).1, 2);
}

#[test]
fn server_failures_are_external() {
    let message = |args: &[&str]| {
        let (value, code) = json(args);
        assert_eq!(
            (code, &value["error"]["code"]),
            (6, &Value::from("external"))
        );
        value["error"]["message"].as_str().unwrap().to_owned()
    };
    assert!(message(&["search", "C++"]).contains("fts5: syntax error"));
    assert!(message(&["search", "a", "--vault", "/fehlt"]).contains("kein Index vorhanden"));
    assert!(message(&["search", "kein-json"]).contains("did not answer with JSON-RPC"));
    assert!(message(&["search", "leer"]).contains("unexpected answer"));
    assert!(
        message(&["search", "schleife", "--chapters"]).contains("does not return another page")
    );
    // Ohne passenden Suchbereich antwortet der Testserver mit einem JSON-RPC-Fehler.
    assert!(message(&["retrieve", "a"]).contains("unerwartet"));
    assert!(message(&["search", "haengt", "--timeout", "1"]).contains("--timeout"));
    assert!(message(&["search", "a", "--server", "/gibt/es/nicht"]).contains("does not start"));
}

#[test]
fn ask_handles_zero_hits_without_model_and_enforces_fts_conflicts() {
    // 0 Treffer bei `--fts` endet mit `found: false` ohne Modell-Laden.
    let output = Command::new(env!("CARGO_BIN_EXE_lm-vault"))
        .env_remove("LM_VAULT")
        .env_remove("LM_MODELS_DIR")
        .args(["--server", SERVER, "ask", "nichts", "--fts", "--json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let val: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(val["status"], "ok");
    assert_eq!(val["command"], "ask");
    assert_eq!(val["data"]["found"], false);
    assert!(val["data"]["answer"].is_null());
    assert!(val["data"]["quotes"].as_array().unwrap().is_empty());
    assert!(val["meta"]["model"].is_null());

    // `--fts` schließt `--scope-path`, `--scope-tag` und `--mode` aus (Exit 2).
    assert_eq!(
        json(&["ask", "fazit", "--fts", "--scope-path", "docs/**"]).1,
        2
    );
    assert_eq!(json(&["ask", " "]).1, 2);

    // Serverfehler bleiben `external` (Exit 6).
    let (err, code) = json(&["ask", "C++", "--fts"]);
    assert_eq!((code, err["error"]["code"].as_str()), (6, Some("external")));

    // `models` steht zur Verfügung.
    let dir = tempfile::tempdir().unwrap();
    let (models, code) = json(&["models", "--models-dir", dir.path().to_str().unwrap()]);
    assert_eq!(code, 0);
    assert_eq!(models["status"], "ok");
    assert_eq!(models["command"], "models");
}
