//! Lauf mit echtem Modell, braucht `LM_MODELS_DIR`.

use serde_json::Value;
use std::fs;
use std::process::Command;

#[test]
#[ignore = "braucht LM_MODELS_DIR"]
fn report_names_the_main_problem() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("app.log");
    let mut text = "2026-12-25T10:00:00Z INFO server started\n".to_owned();
    for i in 0..40 {
        text.push_str(&format!(
            "2026-12-25T10:01:{i:02}Z ERROR connection to postgres at 10.0.0.5:5432 refused, retry {i}\n"
        ));
    }
    text.push_str("2026-12-25T10:02:00Z WARN disk usage at 91 % on /var\n");
    fs::write(&log, text).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lm-log"))
        .args(["report", log.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    println!("{value:#}");
    assert_eq!(value["data"]["levels"]["error"], 40);
    let report = value["data"]["report"].as_str().unwrap().to_lowercase();
    assert!(report.contains("postgres"));
}
