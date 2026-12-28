# Tasks 002: Deterministische Zahlen- & Fakten-Verifikation für Reports

Voraussetzung: Issue & Branch `feat/report-fact-verification` angelegt.

- [ ] **T1** `regex` in `crates/lm-core/Cargo.toml` als Workspace-Dependency aufnehmen (falls noch nicht vorhanden) und `crates/lm-core/src/verify.rs` anlegen (R1, R4, R6) — Export in `crates/lm-core/src/lib.rs`.
- [ ] **T2** Zahlen-Extraktion, Sprach-Normalisierung (DE/EN) und Listenpräfix-Filter implementieren (R1, R4) — `crates/lm-core/src/verify.rs`. Unit-Tests: Ganzzahlen, Dezimalzahlen (DE `,` / EN `.`), Tausendertrennzeichen, Prozentangaben, Listenpräfixe (`1.`, `2)`), identische vs. abweichende Zahlen, leere Eingaben.
- [ ] **T3** [P] Verifikation in `lm-log report` integrieren (R2, R3, R5) — `crates/lm-log/src/report.rs`, `crates/lm-log/src/main.rs`. Unit-Tests mit `Fake`-Generator: Report mit belegten Zahlen → keine Warnung, `unverified_numbers: []`; Report mit erfundener Zahl → Warnung in `report.warnings` + Wert in `data.unverified_numbers`.
- [ ] **T4** [P] Verifikation in `lm-db report` integrieren (R2, R3, R5) — `crates/lm-db/src/ask.rs`, `crates/lm-db/src/main.rs`. Unit-Tests mit `Fake`-Generator: belegte vs. erfundene Zahlen aus SQL-Zeilen.
- [ ] **T5** CLI-Tests für Warnungs- und JSON-Contract-Ausgabe ergänzen (R3, R5) — `crates/lm-log/tests/cli.rs` bzw. Unit-Tests in `lm-db`.
- [ ] **T6** Dokumentation aktualisieren (DE + EN) — `docs/explanation/security.md`, `docs/explanation/security_de.md`, `docs/reference/json-contract.md`, `docs/reference/json-contract_de.md`, `CHANGELOG.md`, `CHANGELOG_de.md`, danach `llms-gen --dir .`.
- [ ] **T7** Verifikation & Gate — Alle Acceptance Criteria (R1–R6) prüfen, `dev-gate --pr` lokal grün ausführen.
