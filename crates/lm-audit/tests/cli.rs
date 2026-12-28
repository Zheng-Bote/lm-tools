//! Prüft `lm-audit` von außen, ohne Modell.

use serde_json::Value;
use std::fs;
use std::io::Write as _;
use std::process::{Command, Stdio};

fn lm_audit(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_lm-audit"))
        .args(args)
        .env_remove("LM_POLICIES")
        .env_remove("LM_MODELS_DIR")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

#[test]
fn rules_lists_default_and_rejects_broken_policy() {
    let out = lm_audit(&["rules", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["contract"], "lm-tools/v1");
    assert_eq!(val["tool"], "lm-audit");
    assert_eq!(val["status"], "ok");
    assert!(val["data"]["rules"].as_array().unwrap().len() >= 4);

    let dir = tempfile::tempdir().unwrap();
    let bad = dir.path().join("bad.toml");
    fs::write(
        &bad,
        "[[rule]]\nid=\"R1\"\nseverity=\"high\"\ndescription=\"d\"\npatterns=[\"[broken\"]\n",
    )
    .unwrap();
    let failed = lm_audit(&["rules", "--policy", bad.to_str().unwrap(), "--json"]);
    assert_eq!(failed.status.code(), Some(3));
    let val: Value = serde_json::from_slice(&failed.stdout).unwrap();
    assert_eq!(val["error"]["code"], "input");
}

#[test]
fn scan_returns_ok_with_summary_and_respects_min_severity() {
    let dir = tempfile::tempdir().unwrap();
    let sample = dir.path().join("pay.py");
    fs::write(
        &sample,
        "h = hashlib.md5(b'x')\nurl = 'http://api.internal'\n",
    )
    .unwrap();

    // Nach ADR 0002/0005 liefern Findings `status: "ok"` und Exit-Code 0.
    let out = lm_audit(&["scan", sample.to_str().unwrap(), "--json"]);
    assert_eq!(out.status.code(), Some(0));
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["status"], "ok");
    assert_eq!(val["data"]["summary"]["files_scanned"], 1);
    assert_eq!(val["data"]["summary"]["total"], 2);
    assert_eq!(val["data"]["summary"]["by_severity"]["high"], 1);
    assert_eq!(val["data"]["summary"]["by_severity"]["medium"], 1);

    let high = lm_audit(&[
        "scan",
        sample.to_str().unwrap(),
        "--min-severity",
        "high",
        "--json",
    ]);
    assert_eq!(high.status.code(), Some(0));
    let val: Value = serde_json::from_slice(&high.stdout).unwrap();
    assert_eq!(val["data"]["summary"]["total"], 1);
    assert_eq!(val["data"]["findings"][0]["rule_id"], "SEC-WEAK-HASH");
}

#[test]
fn scan_reads_stdin_and_rejects_missing_path() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lm-audit"))
        .args(["scan", "--stdin", "--json"])
        .env_remove("LM_POLICIES")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"hashlib.sha1(data)\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["data"]["findings"][0]["file"], "<stdin>");
    assert_eq!(val["data"]["findings"][0]["rule_id"], "SEC-WEAK-HASH");

    let missing = lm_audit(&["scan", "/gibt/es/nicht.py", "--json"]);
    assert_eq!(missing.status.code(), Some(3));
}
