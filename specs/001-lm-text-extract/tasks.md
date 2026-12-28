# Tasks 001: Schema-gestützte Feldextraktion (`lm-text extract`)

Voraussetzung: Issue & Branch `feat/lm-text-extract` angelegt.

- [ ] **T1** Schema-Validierungsfunktion implementieren (R2, R7) — `crates/lm-core/src/tasks/extract.rs`: Datei-Limit (64 KiB), JSON-Objekt-Prüfung, Ablehnung externer `$ref`-URIs. Unit-Tests für gültige, leere, zu große, ungültige und `$ref`-Schemas.
- [ ] **T2** Extraktions-Task mit `Generator`-Trait und JSON-Schema-Grammar implementieren (R3, R4, R5, R7) — `crates/lm-core/src/tasks/extract.rs`, Export in `crates/lm-core/src/tasks/mod.rs`. Unit-Tests mit `Fake`-Generator: gültige Extraktion, ungültiges JSON → `TaskError::InvalidOutput`, Budget-Überschreitung → `TaskError::ContextTooSmall`, Prompt-Aufbau prüft `<text>`-Isolation und Null-Regel.
- [ ] **T3** CLI-Subcommand `extract` in `lm-text` integrieren (R1, R2, R6) — `crates/lm-text/src/main.rs`: `--schema <FILE>`, `Input` (`[FILE]`, `--lang`), Schema-Validierung *vor* `load_engine()`, Plain-Text-Ausgabe (pretty JSON) und `--json`-Ausgabe (`data.extracted`).
- [ ] **T4** [P] CLI-Integrationstests ohne Modell schreiben (R1, R2, R6) — `crates/lm-text/tests/cli.rs`: fehlendes Schema → Exit 3 (`input`), ungültiges Schema → Exit 3, `--help` listet `extract` und `--schema`.
- [ ] **T5** [P] Modelltest mit lokalem GGUF ergänzen (R3, R4) — `crates/lm-text/tests/model.rs` (`#[ignore]`): Extraktion eines einfachen Objekt-Schemas aus deutschem und englischem Text inkl. fehlendem optionalen Feld (`null`).
- [ ] **T6** Dokumentation synchronisieren (DE + EN) — `docs/reference/commands.md`, `docs/reference/commands_de.md`, `docs/reference/json-contract.md`, `docs/reference/json-contract_de.md`, relevante How-to-Guides, `CHANGELOG.md`, `CHANGELOG_de.md`, danach `llms-gen --dir .`.
- [ ] **T7** Verifikation & Gate — Alle Acceptance Criteria (R1–R7) gegen Tests abhaken, `dev-gate --pr` lokal grün ausführen, optional Modelltests mit `--ignored` ausführen.
