# Tasks 008: Strukturierte Prompt-Evaluierung & Golden-Dataset-Regressionstests

Voraussetzung: Issue & Branch `feat/prompt-eval-regression` angelegt. (Kann schrittweise aufgebaut und nach Umsetzung von `001`–`004` um deren Cases erweitert werden.)

- [ ] **T1** Fixture-Schema, Kategorie-Schwellen und Evaluator-Strukturen definieren (R1, R3, R4, R5) — `crates/lm-cli/tests/eval.rs`: Datenmodell für Eval-Cases (`id`, `category`, `tool`, `args`, `input`, `expect`), konfigurierbare Mindest-Pass-Raten pro Kategorie (`thresholds.json`) und deterministische Prüfregeln (`must_contain`, `must_not_contain`, Feld-Checks, `warnings`, `unverified_numbers`).
- [ ] **T2** Non-ignored Unit-Tests für Evaluator & Fixture-Integrität schreiben (R1, R5) — Prüfen, dass alle Dateien unter `tests/fixtures/eval/` valide sind, keine doppelten Case-IDs enthalten und die Bewertungslogik Pass/Fail korrekt erkennt.
- [ ] **T3** [P] Golden-Dataset für Kern-Aufgaben anlegen (DE & EN) (R1, R2) — `tests/fixtures/eval/`:
  - `routing.json` (`lm-route` DE/EN, eindeutige + Grenzfälle),
  - `text.json` (`lm-text categorize`, `tag`, `translate`, `extract`),
  - `grounded.json` (`lm-web ask` / Quellen-Treue inkl. unbeantwortbarer Fälle),
  - `reports.json` (`lm-log report` / `lm-db report` Zahlen-Treue),
  - `injection.json` (Prompt-Injection-Köder DE/EN über `lm-text`, `lm-route`, `lm-log`).
- [ ] **T4** `#[ignore]`-Runner über `lm-tools/v1` JSON-Envelopes implementieren (R3, R4, R6) — Sequenzielle Ausführung der Binaries mit `LM_MODELS_DIR` / `LM_EVAL_MODEL`, Kategorie-Zusammenfassung (Pass-Rate, Median-/Gesamtzeit) und optionaler JSON-Export über `LM_EVAL_OUT`.
- [ ] **T5** Probelauf gegen lokales Referenzmodell (z. B. Qwen3-8B Q4_K_M) dokumentieren (R4) — Basis-Lauf durchführen, unklare oder mehrdeutige Fixtures nachschärfen.
- [ ] **T6** Dokumentation ergänzen (DE + EN) — Hinweis auf das Eval-Kommando in `docs/arc42.md` & `docs/arc42_de.md` (§10 Qualität/Tests), `CHANGELOG.md`, `CHANGELOG_de.md`, danach `llms-gen --dir .`.
- [ ] **T7** Verifikation & Gate — Alle Acceptance Criteria (R1–R6) prüfen, `dev-gate --pr` lokal grün ausführen.
