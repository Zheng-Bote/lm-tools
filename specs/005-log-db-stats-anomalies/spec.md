# Spec 005: Deterministische Anomalie-Erkennung (`lm-log`) & Spalten-Statistik (`lm-db`)

## Ziel & Motivation

*30 Agents Every AI Engineer Must Build* (Kap. 8 – Data Analysis Agent) betont die klare Trennung zwischen deterministischer Statistik/Anomalie-Erkennung und sprachlicher Interpretation durch das LLM.

`lm-log` und `lm-db` folgen bereits dieser Philosophie, lassen aber zwei wertvolle deterministische Analysen aus:
1. `lm-log stats` zählt und gruppiert Meldungen nach Level/Template, erkennt aber keine **zeitlichen Fehler-Spikes** (Bursts von `fatal`/`error`/`warning` in Zeitfenstern).
2. `lm-db info` listet Tabellen, Zeilenanzahl und Spaltentypen, liefert aber auf Wunsch noch keine **Spalten-Statistiken** (Null-Anteil, Kardinalität, Min/Max/Durchschnitt für numerische Spalten), die sowohl für Menschen als auch für spätere Abfragen (`lm-db ask`) extrem hilfreich sind.

Beide Erweiterungen arbeiten **vollständig ohne GGUF-Modell**, rein deterministisch und unter Beibehaltung aller bestehenden Sicherheitsgrenzen (Read-only SQLite, Zeit- und Größenlimits).

## Nutzer-Szenarien

- **Ops / Incident-Analyse:** Führt `lm-log stats app.log` (oder `--anomalies`) aus und sieht sofort: „Spike um 14:20 UTC: 48 errors (Baseline 2.1, z=6.4)“.
- **Datenbank-Exploration:** Führt `lm-db info --stats app.db` aus und erkennt sofort Null-Lücken, Ausreißer-Werte oder unerwartete Kardinalitäten, ohne manuell zehn SQL-Queries schreiben zu müssen.

## Anforderungen (Acceptance Criteria)

### Teil A: `lm-log` Zeitfenster-Anomalien

- **R1 (Zeitfenster-Aggregation):** WHEN `lm-log stats` or `lm-log report` parses entries that contain recognizable timestamps (ISO-8601 oder Syslog), THE SYSTEM SHALL group error/warning/fatal entries into fixed time buckets (Standard: 1 Minute, konfigurierbar über `--bucket <SECONDS>`, z. B. `60` bis `86400`).
- **R2 (Deterministische Spike-Erkennung):** WHEN at least `N >= 5` non-empty time buckets exist, THE SYSTEM SHALL compute Modified Z-Score via Median and MAD (`0.6745 * (x - median) / MAD`), falling back to classical Z-Score (`(x - mean) / stddev`) when `MAD == 0` and `stddev > 0`, and flag buckets whose count exceeds the threshold (`score >= 2.5` AND `count >= 3`) as anomalies.
- **R3 (Ausgabe in `lm-log stats` / `report`):**
  - Ohne `--json`: Wenn Anomalien erkannt wurden, wird ein kompakter Abschnitt `Anomalies:` mit Zeitfenster, Zählwert, Baseline und Score ausgegeben.
  - Mit `--json`: Additives Feld `anomalies: [{ "bucket": "...", "count": ..., "baseline": ..., "score": ... }]` (leeres Array, wenn keine gefunden oder zu wenig Zeitstempel vorhanden).
  - In `lm-log report`: Erkannte Top-Anomalien (max. 5) werden zusätzlich im Prompt-Kontext übergeben, sodass der Bericht Spikes benennen kann.
- **R4 (Fehlende Zeitstempel):** WHEN a log has fewer than 5 timestamped buckets (oder gar keine Zeitstempel), THE SYSTEM SHALL NOT fail and SHALL emit `anomalies: []` ohne Störwarnung.

### Teil B: `lm-db info --stats` Spalten-Profilierung

- **R5 (Opt-in über `--stats` & optional `--table`):** WHEN a user runs `lm-db info <DATABASE> --stats`, THE SYSTEM SHALL compute per-table, per-column summary statistics read-only for all user tables (oder nur für die mit `--table <NAME>` angegebene Tabelle; unbekannter Tabellenname → `ErrorCode::Input`, Exit `3`). Ohne `--stats` bleibt `lm-db info` exakt wie bisher schnell und unverändert; `--table` erfordert `--stats`.
- **R6 (Berechnete Kennzahlen je Spalte):** FOR EACH column, THE SYSTEM SHALL compute:
  - `non_null`: Anzahl nicht-leerer Werte (`COUNT(col)`),
  - `nulls`: `rows - non_null`,
  - `distinct`: Anzahl unterschiedlicher Werte (`COUNT(DISTINCT col)`),
  - für numerische Werte (`typeof(col) IN ('integer', 'real')`, wenn mindestens ein numerischer Wert vorliegt): `min`, `max`, `avg`.
- **R7 (Sicherheits- & Ressourcen-Invarianten):** WHEN `--stats` executes SQLite queries, THE SYSTEM SHALL enforce the exact same read-only connection flags, authorizer, 30-second total timeout (`progress_handler`), and 64 MiB value limit as `lm-db query`, and SHALL properly quote all table/column identifiers.
- **R8 (Additives JSON-Schema):** WHEN `--stats` is set with `--json`, EACH column object in `data.tables[].columns[]` SHALL contain a `stats` object (`non_null`, `nulls`, `distinct`, `min`, `max`, `avg`); without `--stats`, `stats` is omitted (`skip_serializing_if = "Option::is_none"`).

## Nicht-Ziele

- Keine externe Statistik- oder Zeitreihen-Bibliothek (reine Standard-Mathematik in Rust).
- Keine automatische Ausreißer-Abfrage über `lm-db ask` (bleibt explizite User-Frage).
- Keine Streaming-Umstellung von `lm-log` (bekannter Befund in `review-project.md` bleibt unberührt).

## Geklärte Entscheidungen

- **Spike-Verfahren in `lm-log` (R2):** Modified Z-Score (Median/MAD) mit deterministischem Fallback auf klassischen Z-Score bei `MAD == 0`.
- **Tabellen-Filter in `lm-db info --stats` (R5):** Optionales `--table <NAME>` (`requires = "stats"`), um große Datenbanken gezielt zu profilieren.

## Technischer Plan (Kompakt)

- **`crates/lm-log/src/parse.rs` (und optional `crates/lm-log/src/anomaly.rs`):**
  - Beim Parsen von Zeitstempeln den Bucket-Schlüssel extrahieren (ISO-8601 `YYYY-MM-DDTHH:MM` bzw. auf `--bucket`-Sekunden gerundeter Unix-/Kalender-Bucket ohne neue `chrono`-Dependency – einfache Kalender-Arithmetik in Rust reicht, analog `diagram-gen/src/date.rs`).
  - `pub struct Anomaly { pub bucket: String, pub count: usize, pub baseline: f64, pub score: f64 }`
  - `Stats` erhält `pub anomalies: Vec<Anomaly>`.
- **`crates/lm-log/src/main.rs` & `report.rs`:**
  - Optionales `--bucket <SECONDS>` (Default `60`) für `stats` und `report`.
  - Render-Block für `Anomalies:` + Übergabe der Top-5-Anomalien an `report::run`.
- **`crates/lm-db/src/database.rs` & `main.rs`:**
  - `Column` erhält `#[serde(skip_serializing_if = "Option::is_none")] pub stats: Option<ColumnStats>`.
  - `database::info_with_stats(path, table_filter)` nutzt eine einzelne aggregierende Query pro Spalte (oder Tabelle) unter aktivem Authorizer + gemeinsamem 30s-Deadline-Budget (`Instant::now()`).
- **Keine neuen Abhängigkeiten:** Keine neuen Crates erforderlich.

## Constitution- & Guardrail-Check

- [x] Schichten: rein innerhalb `lm-log` und `lm-db`, keine Werkzeug-Querabhängigkeiten
- [x] Keine neue Third-Party-Dependency
- [x] `lm-db` bleibt strikt read-only mit Authorizer, Limit und Timeout
- [x] Kein `unsafe`, kein `.unwrap()` im Produktivcode
- [x] `lm-tools/v1`-Contract additiv eingehalten
