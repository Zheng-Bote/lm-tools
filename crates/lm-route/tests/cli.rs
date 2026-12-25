use serde_json::Value;
use std::fs;
use std::process::Command;

fn matrix(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_lm-route"))
        .args(["matrix", "--json"])
        .args(args)
        .env_remove("LM_ROUTES")
        .output()
        .unwrap();
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn shows_default_and_custom_matrix() {
    assert_eq!(matrix(&[])["status"], "ok");

    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("routes.toml");
    let route =
        |name: &str| format!("[[route]]\nname = \"{name}\"\ndescription = \"x\"\nagent = \"y\"\n");
    fs::write(&file, route("a") + &route("b")).unwrap();
    let own = matrix(&["--matrix", file.to_str().unwrap()]);
    assert_eq!(own["data"]["routes"].as_array().unwrap().len(), 2);

    fs::write(&file, route("a")).unwrap();
    let broken = matrix(&["--matrix", file.to_str().unwrap()]);
    assert_eq!(broken["error"]["code"], "input");
}
