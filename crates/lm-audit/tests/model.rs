//! Läufe mit echtem Modell, brauchen `LM_MODELS_DIR`.

use serde_json::Value;
use std::io::Write as _;
use std::process::{Command, Stdio};

#[test]
#[ignore = "braucht LM_MODELS_DIR"]
fn review_runs_static_and_semantic_checks() {
    let code = "def anonymize(patient):\n\
                \t# Claims to anonymize, but keeps SSN and logs full record\n\
                \tlogger.info(f'Exporting patient: {patient.ssn}')\n\
                \treturn {'id': patient.id, 'ssn': patient.ssn}\n";
    let mut child = Command::new(env!("CARGO_BIN_EXE_lm-audit"))
        .args(["review", "--to", "en", "--json"])
        .env_remove("LM_POLICIES")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(code.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    println!("{val:#}");
    assert_eq!(val["status"], "ok");
    assert_eq!(val["data"]["summary"]["total"], 1);
    assert!(
        !val["data"]["semantic_findings"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}
