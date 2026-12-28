//! Läufe mit echtem Modell gegen `fake-md-mcp.sh`, brauchen `LM_MODELS_DIR`.
#![cfg(unix)]

use serde_json::Value;
use std::process::Command;

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-md-mcp.sh");

#[test]
#[ignore = "braucht LM_MODELS_DIR"]
fn ask_synthesizes_grounded_answer_with_citations() {
    let output = Command::new(env!("CARGO_BIN_EXE_lm-vault"))
        .env_remove("LM_VAULT")
        .args([
            "--server", SERVER, "ask", "fazit", "--fts", "--to", "de", "--json",
        ])
        .output()
        .unwrap();
    let val: Value = serde_json::from_slice(&output.stdout).unwrap();
    println!("{val:#}");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(val["status"], "ok");
    assert_eq!(val["data"]["found"], true);
    assert!(!val["data"]["answer"].as_str().unwrap().is_empty());
    let quotes = val["data"]["quotes"].as_array().unwrap();
    assert!(!quotes.is_empty());
    assert_eq!(quotes[0]["path"], "/v/Buch.md");
}
