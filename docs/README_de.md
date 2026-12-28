# lm-tools Dokumentation

> [English](README.md) | Deutsch

`lm-tools` sind zehn Kommandozeilenwerkzeuge in Rust; neun `lm-*`-Werkzeuge arbeiten mit
lokalen GGUF-Modellen (mit modellfreien Befehlen wie `lm-audit scan` und
`lm-vault search`/`retrieve`), und `diagram-gen` steht für sich und zeichnet Gantt- und
Swimlane-Diagramme. Der
Überblick, die Voraussetzungen, die Installation und die bekannten Grenzen
stehen im [README](../README_de.md). Jede Seite gibt es auf Englisch
(`<name>.md`) und Deutsch (`<name>_de.md`); alle Diagramme sind auf Englisch beschriftet.

## Tutorials

| Seite | Inhalt |
| :--- | :--- |
| [Erste Schritte](tutorials/getting-started_de.md) | Installation, Modell laden, erste Zusammenfassung |

## How-to Guides

| Seite | Inhalt |
| :--- | :--- |
| [Modelle verwalten](how-to/manage-models_de.md) | Katalog, Downloads, eigenes Verzeichnis, `--model` |
| [Texte bearbeiten](how-to/process-text_de.md) | Zusammenfassen, übersetzen, taggen, kategorisieren, JSON extrahieren, routen |
| [Logs und Datenbanken auswerten](how-to/analyze-logs-and-databases_de.md) | `lm-log` (Statistik, Anomalien, Bericht) und `lm-db` (Info/Statistik, Abfrage, Bericht) |
| [Webseiten auswerten](how-to/analyze-web-pages_de.md) | `lm-web` mit HTTP und Chromium |
| [Vault durchsuchen](how-to/search-vault_de.md) | `lm-vault` mit `md-mcp`: Volltext, hybrid, Kapitel, lokales `ask` |
| [Git und GitHub](how-to/git-and-github_de.md) | `lm-git` für Diffs, Commits, Issues, PRs und Branches |
| [In Skripten nutzen](how-to/use-in-scripts_de.md) | JSON, Exit-Codes und `jq` |

## Referenz

| Seite | Inhalt |
| :--- | :--- |
| [Befehle](reference/commands_de.md) | Alle Werkzeuge, Unterbefehle und Optionen |
| [JSON-Contract](reference/json-contract_de.md) | Umschlag, Fehlercodes, Exit-Codes, `data` je Befehl |
| [Modelle](reference/models_de.md) | Katalog, Hardware-Budget, Auswahlregeln, Quantisierung |
| [JSON-Schema](contract/envelope.v1.schema.json) | Maschinenlesbares Schema des Umschlags |

## Explanation

| Seite | Inhalt |
| :--- | :--- |
| [Modellauswahl](explanation/model-selection_de.md) | Speicherbudget, Rangfolge, Quantisierung |
| [Sicherheit](explanation/security_de.md) | Vertrauensgrenzen, Anweisungen im Text, `lm-db`, `lm-web`, Downloads |

## Architektur und Entscheidungen

| Seite | Inhalt |
| :--- | :--- |
| [arc42](arc42_de.md) | Architektur in zwölf Abschnitten, mit eingebundenen Diagrammen |
| [Architekturdiagramme](architecture/README_de.md) | Index der D2- und C4-Diagramme, Quellen, Rendering |
| [ADR 0001](adr/0001-inference-llama-cpp-2_de.md) | Inferenz mit llama-cpp-2 |
| [ADR 0002](adr/0002-json-contract_de.md) | Einheitlicher JSON-Contract |
| [ADR 0003](adr/0003-vault-search-via-md-mcp_de.md) | Vault-Suche über md-mcp |
| [ADR 0004](adr/0004-diagram-gen-standalone-binary_de.md) | diagram-gen als eigenständiges Binary |
| [ADR 0005](adr/0005-lm-audit-policy-scanner_de.md) | Lokaler Policy-Scanner `lm-audit` |
| [ADR 0006](adr/0006-lm-vault-local-synthesis_de.md) | Lokale Synthese in `lm-vault` |
| [Änderungen](../CHANGELOG_de.md) | Alle nennenswerten Änderungen je Version |

## Projektstatus

Die Plattform-, Test- und Projektgrenzen stehen unter
[Bekannte Grenzen](../README_de.md#bekannte-grenzen).
