# Tasks 003: Prompt-Injection-Heuristik als Warn-Layer (`lm-core`)

Voraussetzung: Issue & Branch `feat/prompt-injection-guard` angelegt.

- [ ] **T1** Heuristik-Scanner in `lm-core` implementieren (R1, R2) — `crates/lm-core/src/guard.rs`, Export in `crates/lm-core/src/lib.rs`: `Signal`-Enum, `ScanResult`, `scan_input()` mit `OnceLock` für DE/EN-Muster (`instruction_override`, `role_hijack`, `delimiter_escape`, `tool_hijack`). Unit-Tests für positive Treffer (DE/EN), harmlose Fachtexte (False-Positive-Guard), Mehrfachtreffer-Deduplizierung und Sonderzeichen.
- [ ] **T2** Gemeinsamen CLI-Helper & Flag-Struct in `lm-cli` anlegen (R3, R4) — `crates/lm-cli/src/lib.rs`: `InputGuard`-Args-Struct + `check_input(text, strict, report)` mit Warnung im Normalmodus und `Failure(ErrorCode::Input)` im Strict-Modus. Unit-Tests für beide Modi.
- [ ] **T3** [P] Integration in `lm-text`, `lm-route` und `lm-git issue` (R1, R3, R4, R5) — `crates/lm-text/src/main.rs`, `crates/lm-route/src/main.rs`, `crates/lm-git/src/main.rs`. Sicherstellen, dass modellfreie Befehle (`models`, `matrix`, `branch-*`, `push`, `pull`) weder scannen noch das Flag akzeptieren.
- [ ] **T4** [P] Integration in `lm-web` (`summarize`, `ask`) und `lm-log` (`report`) (R1, R3, R4, R5) — `crates/lm-web/src/main.rs`, `crates/lm-log/src/main.rs`. Sicherstellen, dass `lm-web fetch` und `lm-log stats` unberührt bleiben.
- [ ] **T5** CLI-Integrationstests ohne Modell schreiben (R3, R4, R5) — `crates/lm-text/tests/cli.rs`, `crates/lm-web/tests/cli.rs`, `crates/lm-log/tests/cli.rs`, `crates/lm-route/tests/cli.rs`: Strict-Flag bricht vor Modell-Laden mit Exit `3` (`input`) ab; modellfreie Befehle lehnen Strict-Flag mit Exit `2` (`usage`) ab.
- [ ] **T6** Dokumentation aktualisieren (DE + EN) — `docs/explanation/security.md`, `docs/explanation/security_de.md` (inkl. ehrlicher Grenzen R6), `docs/reference/commands.md`, `docs/reference/commands_de.md`, `CHANGELOG.md`, `CHANGELOG_de.md`, danach `llms-gen --dir .`.
- [ ] **T7** Verifikation & Gate — Alle Acceptance Criteria (R1–R6) prüfen, `dev-gate --pr` lokal grün ausführen.
