# lm-tools

CLI-Werkzeuge in Rust, die mit lokalen Sprachmodellen arbeiten. Primär für macOS
(Apple Silicon, Metal), sekundär für Linux (CPU, noch nicht getestet). Deutsch und Englisch.

| Crate | Inhalt |
|---|---|
| `lm-core` | Hardware-Erkennung, Modellauswahl, Inferenz, JSON-Contract |
| `lm-text` | Texte zusammenfassen, übersetzen, verschlagworten, kategorisieren |

## Installation

Benötigt werden Rust, CMake, ein C++-Compiler und libclang (macOS: Xcode Command Line Tools),
auf Linux zusätzlich OpenMP (`libgomp`).

```sh
cargo install --path crates/lm-text
```

## Modelle

Die Werkzeuge laden keine Modelle herunter. Sie brauchen ein Verzeichnis mit GGUF-Dateien:

```sh
export LM_MODELS_DIR=/pfad/zu/gguf
lm-text models      # zeigt Hardware, gefundene Modelle und die Auswahl
```

Gewählt wird das ranghöchste Modell aus
[`models.toml`](crates/lm-core/src/models.toml), das zur Hardware und in den Speicher
passt. `--model DATEI` umgeht die Auswahl.

## Benutzung

```sh
lm-text summarize bericht.txt
lm-text translate brief.md                 # in die jeweils andere Sprache
cat artikel.txt | lm-text tag --max 3
lm-text categorize mail.txt --categories Rechnung,Termin,Werbung
```

Ohne Datei wird stdin gelesen. `--lang de|en` legt die Sprache der Eingabe fest.

Anweisungen im Text behandeln die Prompts als Daten. Das ist kein sicherer Schutz: Ausgaben zu
fremden Texten nicht ungeprüft weiterverarbeiten.

## JSON-Ausgabe

Mit `--json` liefern alle Werkzeuge denselben Umschlag, auch bei Fehlern:

```json
{
  "contract": "lm-tools/v1",
  "tool": "lm-text",
  "tool_version": "0.1.0",
  "command": "tag",
  "status": "ok",
  "data": { "tags": ["Bahn", "Sperrung"] },
  "error": null,
  "warnings": [],
  "meta": { "model": "Qwen3-8B-Q4_K_M.gguf", "language": "de", "duration_ms": 1200 }
}
```

| Befehl | `data` |
|---|---|
| `summarize` | `summary` |
| `translate` | `translation`, `from`, `to` |
| `tag` | `tags` |
| `categorize` | `category` |
| `models` | `hardware`, `memory_budget_bytes`, `models`, `selected`, `hint` |

Regeln, Fehler- und Exit-Codes: [ADR 0002](docs/adr/0002-json-contract.md),
[Schema](docs/contract/envelope.v1.schema.json).

## Entwicklung

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
LM_MODELS_DIR=/pfad/zu/gguf cargo test --release -p lm-text --test model -- --ignored --test-threads=1
```

## Lizenz

Apache-2.0, siehe [LICENSE](LICENSE).
