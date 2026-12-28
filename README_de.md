# lm-tools

> [English](README.md) | Deutsch

CLI-Werkzeuge in Rust, die mit lokalen Sprachmodellen arbeiten. Primär für macOS
(Apple Silicon, Metal), sekundär für Linux (CPU). Deutsch und Englisch. Die Werkzeuge
teilen sich die Crates `lm-cli` und `lm-core`; nur `diagram-gen` steht für sich und braucht
kein Modell. Die Architektur steht in [docs/arc42_de.md](docs/arc42_de.md).

## Architektur

![Architecture](docs/diagrams/architecture.svg)

Übersicht der Werkzeuge, der gemeinsamen Crates, lokaler Daten und externer
Dienste. Weitere Diagramme und Quellen: [docs/architecture/README_de.md](docs/architecture/README_de.md).

## Voraussetzungen

- Rust, CMake, ein C++-Compiler und libclang (macOS: Xcode Command Line Tools), auf
  Linux zusätzlich OpenMP (`libgomp`).
- Ein Verzeichnis mit GGUF-Modellen; `lm-models` kann es füllen. Für `lm-web --js`
  werden Chrome oder Chromium benötigt, für GitHub-Aktionen `git` und `gh`.
- Für `lm-vault`: den Server `md-mcp` aus
  [md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher) im `PATH`
  und einen mit `md-indexer` indexierten Vault; `retrieve` und der Standard-Modus von
  `ask` brauchen zusätzlich Ollama für die Vektoren (`search` und `ask --fts`
  funktionieren ohne Ollama). `search` und `retrieve` brauchen kein GGUF-Modell; `ask`
  lädt bei Bedarf ein lokales GGUF-Modell.

## Installation

### Fertige Programme für macOS

Für Apple Silicon ab macOS 14 enthält das Release die fertigen Programme:

```sh
curl -LO https://github.com/Zheng-Bote/lm-tools/releases/download/v0.3.0/lm-tools-v0.3.0-macos-arm64.tar.gz
tar xzf lm-tools-v0.3.0-macos-arm64.tar.gz
mkdir -p ~/.local/bin
cp lm-tools-v0.3.0-macos-arm64/bin/* ~/.local/bin/
```

Die Programme sind nicht mit einem Apple-Zertifikat signiert. Wer das Archiv mit dem Browser
lädt, bei dem sperrt macOS sie; `xattr -d com.apple.quarantine ~/.local/bin/{lm-*,diagram-gen}` hebt
die Sperre auf. Prüfsummen und SBOMs hängen am [Release](https://github.com/Zheng-Bote/lm-tools/releases).

### Aus dem Quellcode

```sh
for tool in lm-text lm-log lm-db lm-git lm-models lm-route lm-web lm-vault lm-audit diagram-gen; do
  cargo install --locked --root ~/.local --path crates/$tool
done
```

Die Programme liegen danach in `~/.local/bin`; der Ordner muss im `PATH` sein. Ohne
`--root ~/.local` landen sie in `~/.cargo/bin`. Zum Aktualisieren denselben Befehl erneut
ausführen, zum Entfernen `cargo uninstall --root ~/.local lm-text`.

`agent-kit` installiert ein Python-Programm, das ebenfalls `diagram-gen` heißt. Beide erzeugen
dieselben SVGs, verwendet wird das zuletzt installierte. Das Kopieren aus dem Archiv
überschreibt das Python-Programm; `cargo install` braucht dafür `--force`. `./install.sh --apply`
in `agent-kit` stellt das Python-Programm wieder her.

## Schnellstart

```sh
mkdir -p /pfad/zu/gguf
export LM_MODELS_DIR=/pfad/zu/gguf
lm-models download Qwen3-8B --quant Q4_K_M
lm-text summarize bericht.txt
```

Modelle werden nur auf ausdrücklichen Befehl von Hugging Face geladen. Das
Modellverzeichnis muss existieren. Ein vollständiger Ablauf steht im
[Tutorial](docs/tutorials/getting-started_de.md); die Befehle und Optionen in der
[Befehlsreferenz](docs/reference/commands_de.md).

## Werkzeuge

| Werkzeug | Aufgabe |
| :--- | :--- |
| `lm-text` | Texte zusammenfassen, übersetzen, verschlagworten, kategorisieren und schemakonformes JSON extrahieren |
| `lm-log` | Logs zählen, gruppieren, Zeitfenster-Anomalien erkennen und zahlengeprüfte Berichte erzeugen |
| `lm-db` | SQLite-Datenbanken lesend untersuchen (mit optionaler Spalten-Statistik), in SQL oder Alltagssprache abfragen, Ergebnisse beschreiben |
| `lm-git` | Änderungen beschreiben, Commits, Issues und Pull Requests entwerfen, Branches und Remote verwalten |
| `lm-models` | empfohlene Modelle auflisten und von Hugging Face herunterladen |
| `lm-route` | Prompts anhand einer Matrix einem Agenten zuordnen (optional Regex-Fast-Path und `--explain`); empfiehlt nur |
| `lm-web` | Webseiten als Markdown laden, zusammenfassen und befragen |
| `lm-vault` | Indexierten Markdown-Vault über `md-mcp` durchsuchen, Kapitel laden und belegte Antworten erzeugen (`ask`) |
| `lm-audit` | Dateien oder Code lokal gegen TOML-Policies prüfen und optional semantisch bewerten |
| `diagram-gen` | Gantt- und Swimlane-Diagramme offline als SVG-Dateien erzeugen; ohne Modell, ohne JSON-Contract |

Anleitungen: [How-to Guides](docs/README_de.md#how-to-guides). Außer bei `diagram-gen` stehen die Ausgabe mit
`--json` und die `data`-Felder je Befehl im
[JSON-Contract](docs/reference/json-contract_de.md).

## Bekannte Grenzen

- Geprüft wurde nur auf Apple Silicon (M5 Max, 64 GB, macOS 27) mit Qwen3-8B Q4_K_M. Linux ist
  noch nie gebaut oder getestet worden.
- `lm-git` wurde mit GitHub nur gegen einen Ersatz für `gh` getestet.
- PostgreSQL für `lm-db` und Multi-GPU sind zurückgestellt.
- Die GitHub Actions prüfen Sicherheit und Lizenzen; sie bauen und testen das
  Projekt nicht.
- Verhalten und Grenzen von `lm-db`, `lm-git`, `lm-vault`, `lm-web` und `lm-route` sowie der Umgang
  mit Anweisungen in fremden Texten stehen unter
  [Sicherheit](docs/explanation/security_de.md) und in den How-to Guides.

## Links

- [Dokumentation: Einstieg und Navigation](docs/README_de.md)
- [Tutorial: Erste Schritte](docs/tutorials/getting-started_de.md)
- [Befehle](docs/reference/commands_de.md), [Modelle](docs/reference/models_de.md),
  [JSON-Contract](docs/reference/json-contract_de.md)
- [Modellauswahl](docs/explanation/model-selection_de.md),
  [Sicherheit](docs/explanation/security_de.md)
- [arc42](docs/arc42_de.md), [Architekturdiagramme](docs/architecture/README_de.md)
- [ADR 0001: Inferenz mit llama-cpp-2](docs/adr/0001-inference-llama-cpp-2_de.md),
  [ADR 0002: JSON-Contract](docs/adr/0002-json-contract_de.md),
  [ADR 0003: Vault-Suche über md-mcp](docs/adr/0003-vault-search-via-md-mcp_de.md),
  [ADR 0004: diagram-gen als eigenständiges Binary](docs/adr/0004-diagram-gen-standalone-binary_de.md),
  [ADR 0005: Lokaler Policy-Scanner lm-audit](docs/adr/0005-lm-audit-policy-scanner_de.md),
  [ADR 0006: Lokale Synthese in lm-vault](docs/adr/0006-lm-vault-local-synthesis_de.md)
- [JSON-Schema](docs/contract/envelope.v1.schema.json),
  [Änderungen](CHANGELOG_de.md)

## Lizenz

Apache-2.0, siehe [LICENSE](LICENSE) und [NOTICE](NOTICE).
