# Changelog

> [English](CHANGELOG.md) | Deutsch

Alle nennenswerten Änderungen an `lm-tools`. Das Format folgt
[Keep a Changelog](https://keepachangelog.com/de/1.0.0/).

## [Unreleased]

### Added

- `lm-audit`: zweistufiger lokaler Policy- und Compliance-Scanner (ADR 0005) mit
  deklarativen TOML-Regeln (`rules`, `scan` ohne Modell, sicheres `std::fs`-Traversal)
  und optionalem lokalem semantischem GGUF-Review (`review`).
- `lm-vault ask` (mit optionalem `--fts` ohne Ollama) und `lm-vault models` (ADR 0006):
  quellen-geerdete lokale Synthese über geladene Vault-Kapitel mit Wortlaut-Zitatprüfung
  und Zuordnung von `path`/`heading`/`result` je Zitat, über gemeinsames
  `lm-core::tasks::ask` für `lm-web` und `lm-vault`.
- `lm-text extract --schema <FILE>` extrahiert strukturierte JSON-Daten anhand einer
  lokalen JSON-Schema-Datei (≤ 64 KiB, ohne externe `$ref`-Verweise) über
  Grammar-gesteuerte lokale Inferenz.
- Deterministische Zahlenprüfung für `lm-log report` und `lm-db report`: Zahlen im
  generierten Bericht werden gegen die exakt an das Modell übergebenen Daten geprüft
  (inkl. DE/EN-Dezimal- und Tausenderformaten); unbelegte Zahlen lösen eine Warnung aus
  und stehen unter `data.unverified_numbers`.
- Heuristische Prompt-Injection-Vorprüfung (`lm-core::guard`) für modellgestützte Befehle
  mit fremdem Text (`lm-text`, `lm-web summarize`/`ask`, `lm-log report`, `lm-route route`,
  `lm-git issue`): meldet im Standardmodus nicht-destruktive `warnings` und lehnt mit
  `--strict-input` verdächtige Eingaben vor dem Modell-Laden ab (Exit-Code 3).
- `lm-route route --explain` liefert `confidence` (`high`, `medium`, `low`) und eine kurze
  englische `reason` über Grammar-gesteuerte Klassifikation (`lm-core::tasks::classify::run_explained`).
- Eigene `lm-route`-Matrizen unterstützen optionale `patterns`-Regex-Listen für einen
  deterministischen Fast-Path ohne Modell-Laden (`source: "rule"` vs. `"model"`, umgehbar
  mit `--no-fast-path`).
- Deterministische Zeitfenster-Anomalie-Erkennung in `lm-log stats` und `lm-log report`
  (`--bucket <SECONDS>`, Modified Z-Score mit Z-Score-Fallback, `data.anomalies`).
- Lesende Spalten-Statistik in `lm-db info --stats` (und optional `--table <NAME>`) mit
  `non_null`, `nulls`, `distinct` sowie numerischem `min`/`max`/`avg` je Spalte unter
  aktivem Authorizer, Größen- und 30-Sekunden-Zeitlimit.
- Deterministische Prompt-Evaluierungs- und Golden-Dataset-Regressionssuite
  (`crates/lm-cli/tests/eval.rs`, `tests/fixtures/eval/`): Integritäts- und
  Evaluator-Tests laufen im regulären `cargo test --workspace`; der `#[ignore]`-Runner
  prüft lokale Modelle gegen konfigurierbare Mindest-Pass-Raten pro Kategorie
  (`thresholds.json`) über Routing, Textaufgaben, Quellen-Treue, Bericht-Zahlenprüfung
  und Prompt-Injection-Köder und unterstützt `LM_EVAL_MODEL`, `LM_EVAL_FILTER` sowie
  `LM_EVAL_OUT`.

## [0.3.0] - 2026-12-27

### Added

- `diagram-gen` erzeugt Gantt- und Swimlane-Diagramme offline als SVG-Dateien aus JSON oder
  einer Pipe-Kurzsyntax. Es kann das gleichnamige Python-Programm aus `agent-kit` ersetzen:
  Optionen, Exit-Codes und SVGs sind gleich, die Meldungen englisch. Es braucht weder ein
  Modell noch Python und folgt nicht dem JSON-Contract (ADR 0004).

## [0.2.0] - 2026-12-26

### Added

- `lm-vault` zum Durchsuchen eines indexierten Markdown-Vaults und Laden der Kapitel
  der Treffer: Volltextsuche (`search`) und hybride Suche (`retrieve`) über den
  externen Server `md-mcp`, Kapitelladen mit `--chapters` oder `--output`.
- `llms.txt` listet die englischen Doku-Seiten für KI-Agenten auf; erzeugt mit
  `llms-gen`.

### Changed

- Alle acht Programme geben Hilfe, Fehler, Hinweise und Text jetzt auf Englisch
  statt auf Deutsch aus. Die Sprache erzeugter Berichte
  und Zusammenfassungen steuert weiterhin `--to` (Standard `de`).
- `--lang` gibt es nur noch, wo die Sprache der Eingabe zählt: bei `lm-text` und
  `lm-web` (außer `models`), `lm-git issue` und `lm-route route`. Es steht jetzt
  hinter dem Unterbefehl (`lm-text summarize --lang de`).
  Andere Befehle lehnen es mit Parameterfehler und Exit-Code 2 ab; Skripte, die
  `--lang` an sie übergeben, müssen das unterlassen. JSON-Felder, Fehlercodes und
  Exit-Codes bleiben unverändert.

### Fixed

- Die Dokumentation behauptet nicht mehr, `release-sbom` sei nie gelaufen; er lief
  für v0.1.0 erfolgreich.

## [0.1.0] - 2026-12-25

Erstes Release.

### Added

- Gemeinsamer Kern `lm-core` und das Text-Werkzeug `lm-text`: Hardware-Erkennung,
  Modellauswahl, lokale Inferenz mit `llama-cpp-2` und GGUF-Modellen, Zusammenfassen,
  Übersetzen, Schlagwörter und Kategorien.
- Einheitlicher JSON-Contract `lm-tools/v1` mit Schema und ADR 0002.
- `lm-log` zum Zählen und Gruppieren von Logs und für Berichte, `lm-db` für nur lesende
  SQLite-Abfragen, SQL-Übersetzung und Berichte, `lm-git` für Diffs, Commits, Issues,
  Pull Requests und Branches, `lm-route` zum Zuordnen von Prompts zu Agenten.
- `lm-models` zum Auflisten und Herunterladen empfohlener Modelle von Hugging Face, mit
  Fortsetzen, Bereichsprüfung und SHA-256-Prüfsumme.
- `lm-web` zum Laden, Zusammenfassen und Befragen von Webseiten: Hauptinhalt als
  Markdown, HTTP-Weg und Chromium-Weg mit lokalem Prüf-Proxy.
- Dokumentation auf Englisch (`<name>.md`) und Deutsch (`<name>_de.md`).
- `NOTICE` mit Urheberrecht und Herkunft.
- Fertige Programme für macOS (Apple Silicon) mit Lizenztexten, SBOMs und Prüfsummen, gebaut mit
  `scripts/release/macos.sh`.
- Sicherheitsprüfungen in GitHub Actions (Trivy, OSV-Scanner, `cargo-audit`,
  `cargo-deny`) und der Workflow `release-sbom` für CycloneDX- und SPDX-SBOMs.

### Changed

- Gemeinsames CLI-Verhalten nach `lm-cli` ausgelagert.
- Installation nach `~/.local/bin` beschrieben.
- Projekt in `lm-tools` umbenannt.
- Dokumentation in Tutorial, How-to Guides, Referenz, Explanation, arc42 und
  Architekturdiagramme aufgeteilt; README auf Überblick reduziert.

### Fixed

- Befunde aus den Reviews behoben, darunter Adressschutz und Weiterleitungen in
  `lm-web`, unverschlüsselte Seiten mit `--js`, Prüfsummen und Fortsetzen in
  `lm-models`, nur lesender Schutz in `lm-db`, Modellauswahl und Gruppierung in `lm-log`.
- Modellpfade in der Dokumentation neutral gehalten.

### Security

- `cargo deny`-Baseline mit Lizenz-Allowlist, gepinnten GitHub-Actions und
  Quellenbeschränkung auf crates.io.
- Schutz vor lokalen und privaten Zielen in `lm-web` über geprüfte Namensauflösung und
  einen Prüf-Proxy für Chromium; Prüfung von Download-Namen und Prüfsummen in
  `lm-models`.

[Unreleased]: https://github.com/Zheng-Bote/lm-tools/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/Zheng-Bote/lm-tools/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Zheng-Bote/lm-tools/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Zheng-Bote/lm-tools/releases/tag/v0.1.0
