# lm-tools

CLI-Werkzeuge in Rust, die mit lokalen Sprachmodellen arbeiten. Primär für macOS
(Apple Silicon, Metal), sekundär für Linux (CPU). Deutsch und Englisch. Die Werkzeuge
teilen sich die Crates `lm-cli` und `lm-core`; die Architektur steht in
[docs/arc42.md](docs/arc42.md).

## Architektur

![Architecture](docs/diagrams/architecture.svg)

Übersicht der sieben Werkzeuge, der gemeinsamen Crates, lokaler Daten und externer
Dienste. Weitere Diagramme und Quellen: [docs/architecture/README.md](docs/architecture/README.md).

## Voraussetzungen

- Rust, CMake, ein C++-Compiler und libclang (macOS: Xcode Command Line Tools), auf
  Linux zusätzlich OpenMP (`libgomp`).
- Ein Verzeichnis mit GGUF-Modellen; `lm-models` kann es füllen. Für `lm-web --js`
  werden Chrome oder Chromium benötigt, für GitHub-Aktionen `git` und `gh`.

## Installation

```sh
for tool in lm-text lm-log lm-db lm-git lm-models lm-route lm-web; do
  cargo install --locked --root ~/.local --path crates/$tool
done
```

Die Programme liegen danach in `~/.local/bin`; der Ordner muss im `PATH` sein. Ohne
`--root ~/.local` landen sie in `~/.cargo/bin`. Zum Aktualisieren denselben Befehl erneut
ausführen, zum Entfernen `cargo uninstall --root ~/.local lm-text`.

## Schnellstart

```sh
mkdir -p /pfad/zu/gguf
export LM_MODELS_DIR=/pfad/zu/gguf
lm-models download Qwen3-8B --quant Q4_K_M
lm-text summarize bericht.txt
```

Modelle werden nur auf ausdrücklichen Befehl von Hugging Face geladen. Das
Modellverzeichnis muss existieren. Ein vollständiger Ablauf steht im
[Tutorial](docs/tutorials/erste-schritte.md); die Befehle und Optionen in der
[Befehlsreferenz](docs/reference/befehle.md).

## Werkzeuge

| Werkzeug | Aufgabe |
| :--- | :--- |
| `lm-text` | Texte zusammenfassen, übersetzen, verschlagworten, kategorisieren |
| `lm-log` | Logs zählen und gruppieren, Bericht erzeugen |
| `lm-db` | SQLite-Datenbanken lesend untersuchen, in SQL oder Alltagssprache abfragen, Ergebnis beschreiben |
| `lm-git` | Änderungen beschreiben, Commits, Issues und Pull Requests entwerfen, Branches und Remote verwalten |
| `lm-models` | empfohlene Modelle auflisten und von Hugging Face herunterladen |
| `lm-route` | Prompts anhand einer Matrix einem Agenten zuordnen; empfiehlt nur und führt nichts aus |
| `lm-web` | Webseiten als Markdown laden, zusammenfassen und befragen |

Anleitungen je Werkzeug: [How-to Guides](docs/README.md#how-to-guides). Die Ausgabe mit
`--json` und die `data`-Felder je Befehl stehen im
[JSON-Contract](docs/reference/json-contract.md).

## Bekannte Grenzen

- Geprüft wurde nur auf Apple Silicon (M5 Max, 64 GB) mit Qwen3-8B Q4_K_M. Linux ist
  noch nie gebaut oder getestet worden.
- `lm-git` wurde mit GitHub nur gegen einen Ersatz für `gh` getestet.
- PostgreSQL für `lm-db` und Multi-GPU sind zurückgestellt.
- Der Workflow `release-sbom` ist noch nie gelaufen. Die GitHub Actions prüfen
  Sicherheit und Lizenzen; sie bauen und testen das Projekt nicht.
- Verhalten und Grenzen von `lm-db`, `lm-git`, `lm-web` und `lm-route` sowie der Umgang
  mit Anweisungen in fremden Texten stehen unter
  [Sicherheit](docs/explanation/sicherheit.md) und in den How-to Guides.

## Links

- [Dokumentation: Einstieg und Navigation](docs/README.md)
- [Tutorial: Erste Schritte](docs/tutorials/erste-schritte.md)
- [Befehle](docs/reference/befehle.md), [Modelle](docs/reference/modelle.md),
  [JSON-Contract](docs/reference/json-contract.md)
- [Modellauswahl](docs/explanation/modellauswahl.md),
  [Sicherheit](docs/explanation/sicherheit.md)
- [arc42](docs/arc42.md), [Architekturdiagramme](docs/architecture/README.md)
- [ADR 0001: Inferenz mit llama-cpp-2](docs/adr/0001-inferenz-llama-cpp-2.md),
  [ADR 0002: JSON-Contract](docs/adr/0002-json-contract.md)
- [JSON-Schema](docs/contract/envelope.v1.schema.json),
  [Änderungen](CHANGELOG.md)

## Lizenz

Apache-2.0, siehe [LICENSE](LICENSE).
