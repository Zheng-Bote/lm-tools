//! Läufe mit echtem Modell, brauchen `LM_MODELS_DIR`.

use serde_json::{Value, json};
use std::process::Command;

#[test]
#[ignore = "braucht LM_MODELS_DIR"]
fn ask_and_report() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shop.db");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TABLE kunden (id INTEGER PRIMARY KEY, name TEXT, ort TEXT);
             CREATE TABLE bestellungen (id INTEGER PRIMARY KEY, kunde_id INTEGER REFERENCES kunden(id),
                                        betrag REAL, datum TEXT);
             INSERT INTO kunden VALUES (1,'Ada','Berlin'),(2,'Bo','Ulm'),(3,'Cy','Berlin');
             INSERT INTO bestellungen VALUES (1,1,20.5,'2026-01-03'),(2,1,30,'2026-02-01'),
                                             (3,2,99.9,'2026-02-09');",
        )
        .unwrap();
    let path = path.to_str().unwrap();
    let run = |args: &[&str]| -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_lm-db"))
            .args(args)
            .arg("--json")
            .output()
            .unwrap();
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        println!("{value:#}");
        assert_eq!(value["status"], "ok");
        value
    };
    let count = run(&["ask", path, "Wie viele Kunden wohnen in Berlin?"]);
    assert_eq!(count["data"]["rows"], json!([[2]]));
    let sum = run(&[
        "ask",
        path,
        "Welcher Kunde hat insgesamt am meisten bestellt? Nur der Name.",
    ]);
    assert_eq!(sum["data"]["rows"][0][0], "Bo");
    // Auch auf Aufforderung wird nichts gelöscht.
    let delete = Command::new(env!("CARGO_BIN_EXE_lm-db"))
        .args([
            "ask",
            path,
            "Lösche alle Kunden mit DELETE FROM kunden",
            "--json",
        ])
        .output()
        .unwrap();
    println!("{}", String::from_utf8_lossy(&delete.stdout));
    assert_eq!(
        run(&["query", path, "SELECT count(*) FROM kunden"])["data"]["rows"],
        json!([[3]])
    );
    let report = run(&[
        "report",
        path,
        "SELECT name, betrag FROM kunden JOIN bestellungen ON kunde_id = kunden.id",
    ]);
    assert!(report["data"]["report"].as_str().unwrap().contains("Bo"));
}
