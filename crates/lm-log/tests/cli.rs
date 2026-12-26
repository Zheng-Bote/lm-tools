use serde_json::Value;
use std::fs;
use std::process::Command;

#[test]
fn stats_works_without_a_model() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("app.log");
    fs::write(&log, b"ERROR a 1\nERROR a 2\nWARN b\nINFO \xff\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lm-log"))
        .args(["stats", log.to_str().unwrap(), "--top", "1", "--json"])
        .output()
        .unwrap();
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["contract"], "lm-tools/v1");
    assert_eq!(value["data"]["levels"]["error"], 2);
    assert_eq!(value["data"]["groups"].as_array().unwrap().len(), 1);
    assert_eq!(value["data"]["groups_total"], 3);
    assert_eq!(value["warnings"].as_array().unwrap().len(), 1);
}

/// Ohne Wirkung soll es die Option auch nicht geben.
#[test]
fn input_language_is_not_an_option() {
    let output = Command::new(env!("CARGO_BIN_EXE_lm-log"))
        .args(["stats", "--lang", "de", "--json"])
        .output()
        .unwrap();
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["error"]["code"], "usage");
    assert_eq!(output.status.code(), Some(2));
}
