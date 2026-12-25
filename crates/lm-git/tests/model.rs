//! Läufe mit echtem Modell, brauchen `LM_MODELS_DIR`. `gh` ist eine Attrappe,
//! auf GitHub geschieht nichts.
#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "{args:?}");
}

#[test]
#[ignore = "braucht LM_MODELS_DIR"]
fn drafts_and_publishes_with_a_fake_gh() {
    let root = tempfile::tempdir().unwrap();
    let work = root.path().join("work");
    let bin = root.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let gh = bin.join("gh");
    let log = root.path().join("gh.log");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{0}'\ncat >> '{0}'\necho https://example.com/1\n",
        log.display()
    );
    fs::write(&gh, script).unwrap();
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();

    git(
        root.path(),
        &["init", "-q", "--bare", "-b", "main", "origin.git"],
    );
    git(root.path(), &["init", "-q", "-b", "main", "work"]);
    git(&work, &["remote", "add", "origin", "../origin.git"]);
    fs::write(
        work.join("rabatt.py"),
        "def rabatt(preis):\n    return preis * 0.9\n",
    )
    .unwrap();
    git(&work, &["add", "."]);
    git(&work, &["commit", "-qm", "start"]);
    git(&work, &["push", "-q", "-u", "origin", "main"]);
    git(&work, &["switch", "-q", "-c", "fix/rabatt"]);
    fs::write(
        work.join("rabatt.py"),
        "def rabatt(preis):\n    if preis < 0:\n        raise ValueError(\"Preis ist negativ\")\n    return preis * 0.9\n",
    )
    .unwrap();

    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let run = |args: &[&str]| -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_lm-git"))
            .current_dir(&work)
            .args(args)
            .arg("--json")
            .env("PATH", &path)
            .output()
            .unwrap();
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        println!("{value:#}");
        assert_eq!(value["status"], "ok");
        value
    };
    assert_eq!(run(&["diff"])["data"]["files"][0], "rabatt.py");
    git(&work, &["add", "."]);
    let message = run(&["commit-message"]);
    assert!(message["data"]["title"].as_str().unwrap().contains(':'));
    git(&work, &["commit", "-qm", "fix: negative Preise abweisen"]);
    git(&work, &["push", "-q", "-u", "origin", "fix/rabatt"]);

    let draft = run(&["pr"]);
    assert!(draft["data"]["url"].is_null());
    assert!(!log.exists(), "ohne --create darf gh nicht laufen");

    let created = run(&["pr", "--create", "--draft"]);
    assert_eq!(created["data"]["url"], "https://example.com/1");
    let call = fs::read_to_string(&log).unwrap();
    assert!(call.starts_with("pr\ncreate\n--title\n"), "{call}");
    assert!(
        call.contains("--base\nmain\n--head\nfix/rabatt\n--draft\n"),
        "{call}"
    );
    assert!(
        call.contains(created["data"]["body"].as_str().unwrap()),
        "{call}"
    );

    let notes = work.join("notiz.txt");
    fs::write(
        &notes,
        "App stürzt ab wenn Preis leer ist, seit Version 2, passiert im Warenkorb",
    )
    .unwrap();
    run(&["issue", notes.to_str().unwrap(), "--update", "7"]);
    let call = fs::read_to_string(&log).unwrap();
    assert!(call.starts_with("issue\nedit\n7\n--title\n"), "{call}");
}
