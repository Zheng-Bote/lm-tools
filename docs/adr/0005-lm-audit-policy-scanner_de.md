# ADR 0005: Lokaler Policy- und Compliance-Scanner `lm-audit`

> [English](0005-lm-audit-policy-scanner.md) | Deutsch

Status: vorgeschlagen, 2026-12-28

## Kontext

`lm-tools` prüft eigene Abhängigkeiten und Repositories in der CI bereits mit Trivy, OSV
Scanner, `cargo-audit` und `cargo-deny`. Diese Werkzeuge decken bekannte Schwachstellen,
Lizenzen und allgemeine Secret-Muster ab, können aber weder projekt- oder
domänenspezifische Richtlinien (etwa PII-/PHI-Logging-Regeln, interne API-Vorgaben oder
Team-Konventionen) erzwingen noch semantische Prüfungen offline durchführen, ohne
Quellcode an Cloud-Anbieter zu senden.

Ein zweistufiger lokaler Scanner — zuerst schnelle deterministische TOML-Regeln, danach
optional eine lokale semantische Prüfung mit GGUF-Modell — passt zum Offline- und
Einzelbinary-Modell von `lm-tools` und lässt sich direkt in der Shell wie auch über eine
externe Agent-Runtime aufrufen.

## Entscheidung

- `lm-audit` wird als eigenständiges Werkzeug-Crate `crates/lm-audit` im Workspace
  ergänzt und folgt der bestehenden Schichtung `lm-audit` → `lm-cli` → `lm-core`, ohne
  Abhängigkeit zu anderen Werkzeug-Crates.
- Es wird keine neue Third-Party-Abhängigkeit aufgenommen. `lm-audit` nutzt nur bereits
  im Workspace vorhandene Crates (`clap`, `lm-cli`, `lm-core`, `regex`, `serde`,
  `serde_json`, `toml`) sowie ein tiefenbegrenztes `std::fs::read_dir`-Traversal, das
  Symlinks und Binärdateien überspringt.
- Richtlinien werden deklarativ in TOML beschrieben (`[[rule]]`-Einträge mit `id`,
  `severity`, `description`, `patterns`, optional `mitigations`, `reference` und `hint`),
  analog zu `routes.toml` in `lm-route`.
- Phase 1 (`lm-audit scan`, `lm-audit rules`) läuft rein deterministisch ohne ein
  GGUF-Modell zu laden. Phase 2 (`lm-audit review`) führt zuerst Phase 1 aus und ruft
  danach das lokale Modell über `lm_core::engine::Generator` mit JSON-Schema-Grammar auf.
- `lm-audit` arbeitet strikt lesend: es ändert niemals gescannte Dateien und führt
  gescannten Code niemals aus.
- [ADR 0002](0002-json-contract_de.md) gilt unverändert: gefundene Policy-Verstöße sind
  ein reguläres Scan-Ergebnis (`status: "ok"`, Exit-Code `0`). Maschinen werten
  `data.summary` (Zählungen nach Schweregrad) aus oder filtern die Ausgabe über
  `--min-severity`.

## Gründe

- Die Trennung von `lm-git` hält `lm-git` auf Git-/GitHub-Abläufe fokussiert und erlaubt
  Prüfungen beliebiger Dateien, Ordner oder Piped-Eingaben außerhalb eines Git-Repos.
- Unveränderte Exit-Codes nach [ADR 0002](0002-json-contract_de.md) bewahren die
  Einheitlichkeit aller `lm-*`-Werkzeuge; Skript-Gates bleiben über `jq` auf
  `data.summary` einfach umsetzbar.
- Der Verzicht auf ein `.gitignore`-Crate hält den Abhängigkeitsbaum und die
  `cargo-deny`-Prüffläche in v1 unverändert.
- Phase 2 läuft vollständig lokal, sodass sensibler Quellcode die Maschine nicht verlässt.

## Verworfene Alternativen

- **Unterbefehl `lm-git audit`:** bindet Policy-Scans an Git-Repositories und weitet
  `lm-git` über VCS-Aufgaben hinaus aus.
- **Exit-Code ungleich `0` bei `--fail-on`:** weicht von der festen Zuordnung aus
  [ADR 0002](0002-json-contract_de.md) ab, bei der Exit-Codes ungleich `0` Werkzeugfehler
  bedeuten.
- **`ignore`-Crate für das Verzeichnis-Traversal:** bringt einen neuen Abhängigkeitsbaum
  für v1, obwohl ein begrenztes `std::fs`-Traversal genügt.
- **OPA/Rego oder AST-Parser (`tree-sitter`, `syn`):** schwere Laufzeit- oder
  Grammatik-Abhängigkeiten außerhalb eines schlanken CLI-Werkzeugs.

## Folgen

- Der Workspace wächst auf zehn Werkzeuge; `README.md`, `README_de.md`, `docs/arc42.md`,
  `docs/arc42_de.md`, Architekturdiagramme und `scripts/release/macos.sh` sind bei der
  Umsetzung zu aktualisieren.
- Ohne `.gitignore`-Auswertung stützen sich Verzeichnis-Scans auf explizite Pfade,
  Binär-/Größenlimits und das Überspringen typischer Build-Ordner (wie `.git` und
  `target`), sofern diese nicht ausdrücklich übergeben werden.
- Semantische Treffer aus Phase 2 hängen von der Qualität des lokalen GGUF-Modells ab und
  müssen in Text- wie JSON-Ausgabe klar von deterministischen Phase-1-Treffern getrennt
  werden.
