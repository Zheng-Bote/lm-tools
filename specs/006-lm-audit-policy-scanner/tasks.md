# Tasks 006: Zweistufiger lokaler Policy- & Compliance-Scanner (`lm-audit`)

Voraussetzung: [ADR 0005](../../docs/adr/0005-lm-audit-policy-scanner.md) (DE + EN) menschlich akzeptiert; Issue & Branch `feat/lm-audit` angelegt.

- [ ] **T0** Entwurf [ADR 0005](../../docs/adr/0005-lm-audit-policy-scanner.md) (`_de.md`) prüfen und menschlich auf `accepted`/`angenommen` setzen.
- [ ] **T1** Crate-Grundgerüst anlegen (R7) — `crates/lm-audit/Cargo.toml`, `crates/lm-audit/src/main.rs`: Workspace-Dependencies (`clap`, `lm-cli`, `lm-core`, `regex`, `serde`, `serde_json`, `toml`), `[lints] workspace = true`.
- [ ] **T2** TOML-Policy-Parser & eingebaute Standard-Policies implementieren (R1, R2) — `crates/lm-audit/src/policy.rs`, `crates/lm-audit/src/policies.toml`: `Severity`, `Rule`, `#[serde(deny_unknown_fields)]`, Duplikat-ID-Check, Regex-Validierung, Limits. Unit-Tests für valide/invalide Policies und Standard-Policies.
- [ ] **T3** Deterministischen Phase-1-Scanner implementieren (R3, R6) — `crates/lm-audit/src/scan.rs`: Zeilen-Scan, `mitigations`-Ausschluss, Binärdatei- und Größen-Guard, sicheres Verzeichnis-Traversal (Symlinks überspringen, Tiefenlimit). Unit-Tests für Treffer, entschärfte Zeilen, Binärdateien, große Dateien, verschachtelte Ordner.
- [ ] **T4** Lokalen semantischen Phase-2-Review-Task implementieren (R4, R6) — `crates/lm-audit/src/review.rs`: Prompt mit aktiven Policy-Beschreibungen + `<text>`-Isolation + JSON-Schema-Grammar + Chunking über `lm-core`. Unit-Tests mit `Fake`-Generator.
- [ ] **T5** CLI-Subcommands (`rules`, `scan`, `review`, `models`) & `--json`-Contract verdrahten (R1–R7) — `crates/lm-audit/src/main.rs`.
- [ ] **T6** [P] CLI-Integrationstests ohne Modell schreiben (R2, R3, R5, R7) — `crates/lm-audit/tests/cli.rs`: `rules`, `scan` über Datei/Ordner/stdin, `--min-severity`, Findings liefern Exit `0` mit `status: "ok"` und `data.summary`, invalide Policy → Exit `3`, `--json`-Envelope-Prüfung.
- [ ] **T7** [P] Modelltest mit lokalem GGUF ergänzen (R4) — `crates/lm-audit/tests/model.rs` (`#[ignore]`): semantischer Review auf einem vorbereiteten Beispiel-Snippet.
- [ ] **T8** Release-Skript & Dokumentation aktualisieren (DE + EN) — falls neues Crate: `scripts/release/macos.sh`, `README.md`, `README_de.md`, `docs/arc42.md`, `docs/arc42_de.md`, Architekturdiagramme (`docs/architecture/`), `docs/reference/commands*.md`, `docs/reference/json-contract*.md`, neues How-to, `CHANGELOG*.md`, danach `llms-gen --dir .`.
- [ ] **T9** Verifikation & Gate — Alle Acceptance Criteria (R1–R7) prüfen, `dev-gate --pr` lokal grün ausführen.
