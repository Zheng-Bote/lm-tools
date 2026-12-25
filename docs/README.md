# lm-tools Dokumentation

`lm-tools` sind sieben Kommandozeilenwerkzeuge in Rust, die mit lokalen GGUF-Modellen
arbeiten. Der Überblick, die Voraussetzungen, die Installation und die bekannten Grenzen
stehen im [README](../README.md). Alle Diagramme sind auf Englisch beschriftet, der Text
ist auf Deutsch.

## Tutorials

| Seite | Inhalt |
| :--- | :--- |
| [Erste Schritte](tutorials/erste-schritte.md) | Installation, Modell laden, erste Zusammenfassung |

## How-to Guides

| Seite | Inhalt |
| :--- | :--- |
| [Modelle verwalten](how-to/modelle-verwalten.md) | Katalog, Downloads, eigenes Verzeichnis, `--model` |
| [Texte bearbeiten](how-to/texte-bearbeiten.md) | Zusammenfassen, übersetzen, taggen, kategorisieren, routen |
| [Logs und Datenbanken auswerten](how-to/logs-und-datenbanken-auswerten.md) | `lm-log` und `lm-db` |
| [Webseiten auswerten](how-to/webseiten-auswerten.md) | `lm-web` mit HTTP und Chromium |
| [Git und GitHub](how-to/git-und-github.md) | `lm-git` für Diffs, Commits, Issues, PRs und Branches |
| [In Skripten nutzen](how-to/in-skripten-nutzen.md) | JSON, Exit-Codes und `jq` |

## Referenz

| Seite | Inhalt |
| :--- | :--- |
| [Befehle](reference/befehle.md) | Alle Werkzeuge, Unterbefehle und Optionen |
| [JSON-Contract](reference/json-contract.md) | Umschlag, Fehlercodes, Exit-Codes, `data` je Befehl |
| [Modelle](reference/modelle.md) | Katalog, Hardware-Budget, Auswahlregeln, Quantisierung |
| [JSON-Schema](contract/envelope.v1.schema.json) | Maschinenlesbares Schema des Umschlags |

## Explanation

| Seite | Inhalt |
| :--- | :--- |
| [Modellauswahl](explanation/modellauswahl.md) | Speicherbudget, Rangfolge, Quantisierung |
| [Sicherheit](explanation/sicherheit.md) | Vertrauensgrenzen, Anweisungen im Text, `lm-db`, `lm-web`, Downloads |

## Architektur und Entscheidungen

| Seite | Inhalt |
| :--- | :--- |
| [arc42](arc42.md) | Architektur in zwölf Abschnitten, mit eingebundenen Diagrammen |
| [Architekturdiagramme](architecture/README.md) | Index der D2- und C4-Diagramme, Quellen, Rendering |
| [ADR 0001](adr/0001-inferenz-llama-cpp-2.md) | Inferenz mit llama-cpp-2 |
| [ADR 0002](adr/0002-json-contract.md) | Einheitlicher JSON-Contract |
| [Änderungen](../CHANGELOG.md) | Keep a Changelog, Stand `Unreleased` |

## Projektstatus

Die Plattform-, Test- und Projektgrenzen stehen unter
[Bekannte Grenzen](../README.md#bekannte-grenzen).
