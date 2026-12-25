# lm-tools

CLI-Werkzeuge in Rust, die mit lokalen Sprachmodellen arbeiten. Primär für macOS
(Apple Silicon, Metal), sekundär für Linux (CPU, noch nicht getestet). Deutsch und Englisch.

| Crate | Inhalt |
|---|---|
| `lm-core` | Hardware-Erkennung, Modellauswahl, Inferenz, JSON-Contract |
| `lm-cli` | gemeinsames Verhalten der Werkzeuge: Optionen, Eingabe, Ausgabe |
| `lm-text` | Texte zusammenfassen, übersetzen, verschlagworten, kategorisieren |
| `lm-log` | Logs auswerten, Meldungen gruppieren, Bericht schreiben |
| `lm-db` | SQLite lesend untersuchen, in SQL oder in Alltagssprache abfragen |
| `lm-git` | Änderungen beschreiben, Commits, Issues und Pull Requests entwerfen |
| `lm-models` | empfohlene Modelle auflisten und herunterladen |
| `lm-web` | Webseiten als Markdown laden, zusammenfassen, befragen |
| `lm-route` | Prompts anhand einer Matrix einem Agenten zuordnen |

## Installation

Benötigt werden Rust, CMake, ein C++-Compiler und libclang (macOS: Xcode Command Line Tools),
auf Linux zusätzlich OpenMP (`libgomp`).

```sh
for tool in lm-text lm-log lm-db lm-git lm-models lm-route lm-web; do
  cargo install --locked --root ~/.local --path crates/$tool
done
```

Die Programme liegen danach in `~/.local/bin`; der Ordner muss im `PATH` sein. Ohne
`--root ~/.local` landen sie in `~/.cargo/bin`. Zum Aktualisieren denselben Befehl erneut
ausführen, zum Entfernen `cargo uninstall --root ~/.local lm-text`.

## Modelle

Die Werkzeuge brauchen ein Verzeichnis mit GGUF-Dateien. `lm-models` füllt es:

```sh
export LM_MODELS_DIR=/pfad/zu/gguf
lm-models list                  # Katalog, Eignung für diese Hardware, vorhandene Modelle
lm-models download --dry-run    # zeigt, was geladen würde
lm-models download              # lädt das empfohlene Modell
lm-models download Qwen3-4B --quant Q4_K_M
lm-text models                  # zeigt, welches Modell die Werkzeuge verwenden
```

Geladen wird nur auf diesen Befehl hin, von Hugging Face. Abgebrochene Downloads setzt der
nächste Aufruf fort, die Prüfsumme wird geprüft. Das Verzeichnis muss schon existieren.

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

```sh
lm-log stats app.log                       # nur zählen und gruppieren, ohne Modell
lm-log report app.log --to en

lm-db info shop.db                         # Tabellen, Spalten, Größe
lm-db query shop.db "SELECT * FROM kunden"
lm-db ask shop.db "Wie viele Kunden wohnen in Berlin?"
lm-db report shop.db "SELECT ort, count(*) FROM kunden GROUP BY ort"

lm-git diff --base main
lm-git commit-message                      # für vorgemerkte Änderungen
lm-git pr                                  # Entwurf anzeigen
lm-git pr --create                         # Entwurf auf GitHub anlegen
lm-git issue notizen.txt --update 7
lm-git branch-create feat/neu
lm-git push

lm-web fetch https://example.com/artikel   # Hauptinhalt als Markdown, ohne Modell
lm-web summarize https://example.com/artikel --to de
lm-web ask https://example.com/preise "Was kostet das?"
lm-web fetch https://example.com/app --js  # mit Chromium, für Seiten mit JavaScript

echo "Schreib ein Backup-Skript" | lm-route route
lm-route matrix                            # eigene Matrix mit --matrix oder LM_ROUTES
```

- `lm-db` öffnet Datenbanken nur lesend und lässt nur `SELECT` zu. Bei `ask` steht das
  erzeugte SQL immer in der Ausgabe; es kann die Frage falsch verstehen. PostgreSQL fehlt noch.
- `lm-git` schreibt auf GitHub nur mit `--create`, `--update` oder `push`. Den Hauptbranch
  pusht es nur mit `--allow-default`. Für Issues und Pull Requests wird `gh` benötigt.
- `lm-web` lädt nur `http` und `https`. Lokale und private Adressen brauchen `--allow-local`.
  Das gilt auch für Weiterleitungen und mit `--js` für alles, was die Seite nachlädt. Proxys aus
  der Umgebung nutzt es deshalb nur mit `--allow-local`. Für `--js` muss Chrome oder Chromium
  installiert sein. Seiten mit Login oder Bot-Schutz gehen nicht.
- `lm-web ask` antwortet nur mit Belegen, die wörtlich auf der Seite stehen. Trotzdem kann ein
  Beleg an der Frage vorbeigehen, deshalb werden die Textstellen mit ausgegeben. Bei langen
  Seiten dauert das eine halbe Minute.
- `lm-route` empfiehlt nur und führt nichts aus.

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
| `lm-text summarize` | `summary` |
| `lm-text translate` | `translation`, `from`, `to` |
| `lm-text tag` | `tags` |
| `lm-text categorize` | `category` |
| `lm-log stats` | `lines`, `entries`, `first_timestamp`, `last_timestamp`, `levels`, `groups`, `groups_total` |
| `lm-log report` | wie `stats`, dazu `report` |
| `lm-db info` | `type`, `library_version`, `size_bytes`, `encoding`, `journal_mode`, `user_version`, `tables`, `views`, `indexes` |
| `lm-db query`, `ask` | `sql`, `columns`, `rows`, `truncated`; mit `--dry-run` nur `sql` |
| `lm-db report` | wie `query`, dazu `report` |
| `lm-git diff` | `summary`, `files` |
| `lm-git commit-message`, `pr`, `issue` | `title`, `body`, `url` |
| `lm-git branch-create`, `branch-delete` | `branch` |
| `lm-git push` | `branch`, `commit` |
| `lm-git pull` | `before`, `after` |
| `lm-models list` | `hardware`, `models` |
| `lm-models download` | `name`, `repository`, `path`, `files`, `size_bytes`, `status` (`planned`, `downloaded`, `present`) |
| `lm-web fetch` | `url`, `title`, `markdown` |
| `lm-web summarize` | `url`, `title`, `summary` |
| `lm-web ask` | `url`, `title`, `found`, `answer` (`null`, wenn die Seite nichts dazu enthält), `quotes` (belegende Textstellen) |
| `lm-route route` | `route`, `agent` |
| `lm-route matrix` | `routes` |
| `models` (alle außer `lm-models`) | `hardware`, `memory_budget_bytes`, `models`, `selected`, `hint` |

Regeln, Fehler- und Exit-Codes: [ADR 0002](docs/adr/0002-json-contract.md),
[Schema](docs/contract/envelope.v1.schema.json).

## Entwicklung

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
LM_MODELS_DIR=/pfad/zu/gguf cargo test --release --workspace --test model -- --ignored --test-threads=1
```

## Lizenz

Apache-2.0, siehe [LICENSE](LICENSE).
