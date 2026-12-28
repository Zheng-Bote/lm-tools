# Tasks 005: Deterministische Anomalie-Erkennung (`lm-log`) & Spalten-Statistik (`lm-db`)

Voraussetzung: Issue & Branch `feat/log-db-stats-anomalies` (oder zwei getrennte PRs `feat/lm-log-anomalies` und `feat/lm-db-column-stats`) angelegt.

### Teil A: `lm-log` Anomalien

- [ ] **T1** Zeitstempel-Bucketing ohne externe Datums-Crate implementieren (R1, R4) — `crates/lm-log/src/anomaly.rs` (oder `parse.rs`): Parsing von ISO-8601- und Syslog-Zeitstempeln in konfigurierbare Sekunden-Buckets (`--bucket`, Default `60`). Unit-Tests für ISO-8601 (UTC/Offset/Space), Syslog, ungültige/fehlende Zeitstempel.
- [ ] **T2** Deterministische Spike-Erkennung implementieren (R2, R4) — `crates/lm-log/src/anomaly.rs`: Berechnung von Baseline & Score (Z-Score / Modified Z-Score), Mindestschwelle (`>= 5` Buckets, `count >= 3`), Sortierung nach Score absteigend. Unit-Tests: gleichmäßige Verteilung → keine Anomalie; deutlicher Error-Spike → erkannt; < 5 Buckets → leer; reine INFO-Logs → keine Fehler-Anomalie.
- [ ] **T3** Integration in `lm-log stats` und `lm-log report` (R1, R3) — `crates/lm-log/src/parse.rs`, `crates/lm-log/src/report.rs`, `crates/lm-log/src/main.rs`: `anomalies`-Feld in `Stats`/JSON, Plain-Text-Abschnitt, Übergabe der Top-5-Anomalien an `report::run`. CLI-Tests in `crates/lm-log/tests/cli.rs`.

### Teil B: `lm-db` Spalten-Statistik

- [ ] **T4** [P] Read-only Spalten-Profilierung in `lm-db` implementieren (R5, R6, R7) — `crates/lm-db/src/database.rs`: `ColumnStats`-Struct (`non_null`, `nulls`, `distinct`, `min`, `max`, `avg`), Quoting aller Tabellen-/Spaltennamen, aktiver Authorizer, 64-MiB-Limit, gemeinsames 30s-Timeout-Budget. Unit-Tests: leere Tabelle, gemischte Typen (`NULL`/Text/Int/Real/BLOB), Sonderzeichen in Namen (`"my table"`), Read-only-Invariante.
- [ ] **T5** [P] CLI-Flags `--stats` und `--table <NAME>` (`requires = "stats"`) in `lm-db info` verdrahten (R5, R8) — `crates/lm-db/src/main.rs`: Plain-Text-Ausgabe der Kennzahlen, additives `stats`-Objekt pro Spalte im JSON (ohne `--stats` weggelassen); unbekannte Tabelle → Exit `3`. CLI-/Unit-Tests für `info` mit und ohne `--stats`/`--table`.

### Abschluss

- [ ] **T6** Dokumentation aktualisieren (DE + EN) — `docs/reference/commands.md`, `docs/reference/commands_de.md`, `docs/reference/json-contract.md`, `docs/reference/json-contract_de.md`, How-to-Guides für Logs und Datenbanken, `CHANGELOG.md`, `CHANGELOG_de.md`, danach `llms-gen --dir .`.
- [ ] **T7** Verifikation & Gate — Alle Acceptance Criteria (R1–R8) prüfen, `dev-gate --pr` lokal grün ausführen.
