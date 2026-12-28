//! Prüft `lm-db info --stats` und `--table` von außen, ohne Modell.

use rusqlite::Connection;
use serde_json::Value;
use std::process::Command;

#[test]
fn info_stats_and_table_filter_follow_contract() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.db");
    let db = Connection::open(&path).unwrap();
    db.execute_batch(
        "CREATE TABLE orders (id INTEGER PRIMARY KEY, amount REAL, note TEXT);
         CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT);
         INSERT INTO orders (amount, note) VALUES (10.0, 'a'), (20.0, NULL), (30.0, 'b');
         INSERT INTO notes (body) VALUES ('hi');",
    )
    .unwrap();
    drop(db);
    let db_arg = path.to_str().unwrap();

    // Ohne `--stats` fehlt das `stats`-Feld bei den Spalten.
    let plain_info = Command::new(env!("CARGO_BIN_EXE_lm-db"))
        .args(["info", db_arg, "--json"])
        .output()
        .unwrap();
    assert_eq!(plain_info.status.code(), Some(0));
    let val: Value = serde_json::from_slice(&plain_info.stdout).unwrap();
    assert!(
        val["data"]["tables"][0]["columns"][0]
            .get("stats")
            .is_none()
    );

    // Mit `--stats --table orders` wird nur `orders` profiliert.
    let filtered = Command::new(env!("CARGO_BIN_EXE_lm-db"))
        .args(["info", db_arg, "--stats", "--table", "orders", "--json"])
        .output()
        .unwrap();
    assert_eq!(filtered.status.code(), Some(0));
    let val: Value = serde_json::from_slice(&filtered.stdout).unwrap();
    let tables = val["data"]["tables"].as_array().unwrap();
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0]["name"], "orders");
    assert_eq!(tables[0]["columns"][1]["stats"]["min"], 10.0);
    assert_eq!(tables[0]["columns"][1]["stats"]["max"], 30.0);
    assert_eq!(tables[0]["columns"][1]["stats"]["avg"], 20.0);
    assert_eq!(tables[0]["columns"][2]["stats"]["nulls"], 1);

    // `--table` ohne `--stats` ist ein Parameterfehler (Exit 2).
    let missing_stats = Command::new(env!("CARGO_BIN_EXE_lm-db"))
        .args(["info", db_arg, "--table", "orders", "--json"])
        .output()
        .unwrap();
    assert_eq!(missing_stats.status.code(), Some(2));

    // Unbekannte Tabelle ergibt Eingabefehler (Exit 3).
    let unknown = Command::new(env!("CARGO_BIN_EXE_lm-db"))
        .args(["info", db_arg, "--stats", "--table", "missing", "--json"])
        .output()
        .unwrap();
    assert_eq!(unknown.status.code(), Some(3));
    let val: Value = serde_json::from_slice(&unknown.stdout).unwrap();
    assert_eq!(val["error"]["code"], "input");
}
