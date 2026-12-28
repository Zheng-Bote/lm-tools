# Befehle und Optionen

> [English](commands.md) | Deutsch

Alle zehn Werkzeuge sind eigenständige Programme. Alle außer [`diagram-gen`](#diagram-gen)
teilen die globalen Optionen und haben zusätzlich eine `help`-Unterhilfe (`--help` / `-h`). Die Version (`--version` / `-V`)
geben sie im Klartext aus, auch mit `--json`.

## Gemeinsame Optionen

Diese Optionen akzeptiert jedes Werkzeug außer `diagram-gen` vor oder nach dem Unterbefehl:

| Option | Wert | Bedeutung |
| :--- | :--- | :--- |
| `--models-dir <PATH>` | Verzeichnis | Verzeichnis mit GGUF-Modellen, wird rekursiv durchsucht; Umgebung `LM_MODELS_DIR` |
| `--model <FILE>` | Datei | Genau diese GGUF-Datei verwenden, umgeht die Auswahl |
| `--json` | – | Ausgabe im einheitlichen JSON-Contract `lm-tools/v1` |
| `-v`, `--verbose` | – | Meldungen von llama.cpp auf stderr zeigen |
| `-h`, `--help` | – | Hilfe |
| `-V`, `--version` | – | Version (nur auf Werkzeug-Ebene) |

Ohne Dateiangabe lesen Befehle mit optionalem `[FILE]` `stdin` (`lm-text`-Aufgaben,
`lm-log`, `lm-git issue`, `lm-route route`). Ist `stdin` ein Terminal, erscheint vorher
der Hinweis „Reading from stdin, end with Ctrl-D“ („Lese von stdin, Ende mit Strg-D“)
auf stderr. `--lang <LANGUAGE>` (`de`, `en`) legt die Sprache der Eingabe fest, die sonst
erkannt wird. Es gibt sie nur bei `lm-text` und `lm-web` (außer `models`), `lm-git issue` und
`lm-route route`, jeweils hinter dem Unterbefehl; andere Befehle lehnen sie mit Parameterfehler und Exit-Code 2 ab.
Die Sprache von Berichten, Entwürfen und Übersetzungen steuert `--to`. Der Befehl `models` ist bei allen Werkzeugen außer `lm-models` vorhanden und zeigt
Hardware, gefundene Modelle und Auswahl; er braucht kein Modell. Befehle, die fremden Text
an ein Modell übergeben (`lm-text`-Aufgaben, `lm-web summarize` und `ask`, `lm-log report`,
`lm-route route` sowie `lm-git issue`), prüfen die Eingabe auf typische
Prompt-Injection-Muster und geben bei Treffern eine Warnung aus; mit `--strict-input`
lehnen sie verdächtige Eingaben vor dem Laden eines Modells ab (Exit-Code 3).

## lm-text

`lm-text` fasst Texte zusammen, übersetzt sie, vergibt Schlagwörter, ordnet Kategorien
zu und extrahiert strukturierte Daten nach einem JSON-Schema.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `summarize` | `[FILE]` | Datei oder stdin |
| `translate` | `[FILE]`, `--to <de\|en>` | Zielsprache ohne Angabe: die jeweils andere |
| `tag` | `[FILE]`, `--max <MAX>` (1 bis 5) | `--max 5` |
| `categorize` | `[FILE]`, `--categories <CATEGORIES>` (Pflicht, Komma-getrennt, mindestens zwei verschiedene) | – |
| `extract` | `[FILE]`, `--schema <FILE>` (Pflicht, JSON-Objekt ≤ 64 KiB, kein externes `$ref`), `--max-tokens <N>` (64 bis 4096) | `--max-tokens 1024` |
| `models` | – | – |

## lm-log

`lm-log` wertet Logs aus. `stats` braucht kein Modell, `report` erzeugt einen Bericht mit
dem Modell.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `stats` | `[FILE]`, `--top <TOP>`, `--bucket <SECONDS>` (60 bis 86400) | `--top 20`, `--bucket 60` |
| `report` | `[FILE]`, `--top <TOP>`, `--bucket <SECONDS>` (60 bis 86400), `--to <de\|en>` | `--top 10`, `--bucket 60`, `--to de` |
| `models` | – | – |

## lm-db

`lm-db` untersucht SQLite-Datenbanken nur lesend. `info` und `query` brauchen kein Modell,
`ask` und `report` nutzen es.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `info` | `<DATABASE>`, `--stats`, `--table <NAME>` (erfordert `--stats`) | – |
| `query` | `<DATABASE> <SQL>`, `--limit <LIMIT>` | `--limit 100` |
| `ask` | `<DATABASE> <QUESTION>`, `--limit <LIMIT>`, `--dry-run` | `--limit 100` |
| `report` | `<DATABASE> <SQL>`, `--limit <LIMIT>`, `--to <de\|en>` | `--limit 100`, `--to de` |
| `models` | – | – |

## lm-git

`lm-git` arbeitet mit `git` und `gh`. `branch-create`, `branch-delete`, `push` und `pull`
brauchen kein Modell; `diff`, `commit-message`, `pr` und `issue` nutzen es.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `diff` | `--staged` (schließt `--base` aus), `--base <BASE>`, `--to <de\|en>` | ohne `--base`/`--staged`: alle nicht committeten Änderungen |
| `commit-message` | `--to <de\|en>` | `--to de` |
| `pr` | `--create` (schließt `--update` aus), `--update <NUMBER>`, `--base <BASE>`, `--draft` (braucht `--create`), `--to <de\|en>` | Zielbranch ohne Angabe: der Hauptbranch; `--to de` |
| `issue` | `[FILE]`, `--create`, `--update <NUMBER>`, `--to <de\|en>` | Datei oder stdin; `--to de` |
| `branch-create` | `<NAME>` | – |
| `branch-delete` | `<NAME>` | – |
| `push` | `--allow-default` | Hauptbranch nur mit `--allow-default` |
| `pull` | – | nur Fast-Forward |
| `models` | – | – |

## lm-models

`lm-models` listet den Katalog und lädt Modelle von Hugging Face.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `list` | – | funktioniert auch ohne Modellverzeichnis |
| `download` | `[NAME]`, `--quant <QUANT>`, `--dry-run` | ohne Namen: das für die Hardware empfohlene Modell; ohne `--quant`: die passende Datei |

## lm-route

`lm-route` ordnet einen Prompt einer Kategorie und einem Agenten zu. Es empfiehlt nur und
führt nichts aus.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `route` | `[FILE]`, `--matrix <FILE>` (Umgebung `LM_ROUTES`), `--explain`, `--no-fast-path` | eingebaute Matrix |
| `matrix` | `--matrix <FILE>` (Umgebung `LM_ROUTES`) | eingebaute Matrix |
| `models` | – | – |

Die Matrixdatei ist TOML mit `[[route]]`-Einträgen und den Feldern `name`, `description`
und `agent` sowie einer optionalen Liste `patterns` aus Rust-Regulärausdrücken (höchstens
64 je Route, je höchstens 256 Zeichen) für einen deterministischen Fast-Path ohne
Modell-Laden. Trifft genau eine Route (und ist `--no-fast-path` nicht gesetzt), wird diese
Route sofort zurückgegeben (`source: "rule"`); bei null oder mehreren Treffern entscheidet
das Modell (`source: "model"`). Mit `--explain` liefert `route` zusätzlich `confidence`
(`high`, `medium`, `low`) und eine kurze englische `reason`. Alle Pflichtfelder werden
getrimmt und dürfen nicht leer sein; unbekannte Felder sind ein Fehler, es braucht
mindestens zwei Einträge und jeder `name` muss eindeutig sein. Die eingebaute Matrix
enthält keine `patterns`:

| Name | Beschreibung | Agent |
| :--- | :--- | :--- |
| `architecture` | system design, technology choices, planning, trade-offs, ADRs | `claude` |
| `code-complex` | implementing features, hard bugs, refactoring across several files, concurrency, security | `claude` |
| `code-simple` | small, clearly described code changes in one place, renames, simple tests | `opencode` |
| `scripting` | writing a shell, Python or build script | `opencode` |
| `shell` | running commands now: builds, tests, git, GitHub issues and pull requests, file operations | `opencode` |
| `review` | reviewing or auditing existing code or a diff, without changing it | `agy` |
| `text` | summarizing, translating, tagging or writing prose and documentation | `local` |
| `question` | a general question that can be answered directly, without files or tools | `local` |

Dieselbe Matrix als TOML-Datei, etwa `routes.toml`, als Vorlage für eine eigene. Die eigene
Datei ersetzt die eingebaute Matrix vollständig:

```toml
[[route]]
name = "architecture"
description = "system design, technology choices, planning, trade-offs, ADRs"
agent = "claude"

[[route]]
name = "code-complex"
description = "implementing features, hard bugs, refactoring across several files, concurrency, security"
agent = "claude"

[[route]]
name = "code-simple"
description = "small, clearly described code changes in one place, renames, simple tests"
agent = "opencode"

[[route]]
name = "scripting"
description = "writing a shell, Python or build script"
agent = "opencode"

[[route]]
name = "shell"
description = "running commands now: builds, tests, git, GitHub issues and pull requests, file operations"
agent = "opencode"

[[route]]
name = "review"
description = "reviewing or auditing existing code or a diff, without changing it"
agent = "agy"

[[route]]
name = "text"
description = "summarizing, translating, tagging or writing prose and documentation"
agent = "local"

[[route]]
name = "question"
description = "a general question that can be answered directly, without files or tools"
agent = "local"
```

`agent` ist frei wählbar. So wird die Datei verwendet und geprüft:

```sh
lm-route matrix --matrix routes.toml
```

## lm-web

`lm-web` lädt Webseiten und wandelt den Hauptinhalt in Markdown um. `fetch` braucht kein
Modell, `summarize` und `ask` nutzen es.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `fetch` | `<URL>`, `--js`, `--allow-local` | `http://` oder `https://`; öffentliche Adressen |
| `summarize` | `<URL>`, `--js`, `--allow-local`, `--to <de\|en>` | `--to de` |
| `ask` | `<URL> <QUESTION>`, `--js`, `--allow-local`, `--to <de\|en>` | `--to de` |
| `models` | – | – |

`--js` lädt die Seite mit Chromium statt über den einfachen HTTP-Abruf. `--allow-local`
erlaubt lokale und private Adressen. Einzelheiten zum Verhalten und zu den Schutzgrenzen
stehen in [Webseiten auswerten](../how-to/analyze-web-pages_de.md) und
[Sicherheit](../explanation/security_de.md#lm-web-adressschutz).

## lm-vault

`lm-vault` durchsucht einen von `md-indexer` indexierten Markdown-Vault über den
externen Server `md-mcp`. `search` (schnelle Volltextsuche) und `retrieve` (hybride Suche,
braucht Ollama für die Vektoren) benötigen kein GGUF-Modell; `ask` lädt die Trefferkapitel
und beantwortet eine Frage lokal mit geprüften Wortlaut-Zitaten
([ADR 0006](../adr/0006-lm-vault-local-synthesis_de.md)). Der Server öffnet den Index nur
lesend.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `search` | `<QUERY>`, die folgenden Lade-Optionen | – |
| `retrieve` | `<QUESTION>`, `--scope-path <PATH>` (mehrfach), `--scope-tag <TAG>` (mehrfach), `--mode <ID>`, die folgenden Lade-Optionen | – |
| `ask` | `<QUESTION>`, `--fts` (schließt `--scope-path`/`--scope-tag`/`--mode` aus), `--scope-path <PATH>`, `--scope-tag <TAG>`, `--mode <ID>`, `--limit <LIMIT>`, `--max-chars <CHARS>`, `--to <de\|en>` | `--limit 20`, `--max-chars 100000`, `--to de` |
| `models` | – | – |

Die beiden Befehle teilen diese Lade-Optionen:

| Option | Bedeutung | Standard |
| :--- | :--- | :--- |
| `--limit <LIMIT>` | Höchstens so viele Treffer (1 bis 100) | `--limit 20` |
| `--chapters` | Kapitel der Treffer der Reihe nach laden und ausgeben | – |
| `--output`, `-o <FILE.md>` | Kapitel laden und in diese Markdown-Datei speichern | – |
| `--force` | Vorhandene Datei überschreiben (braucht `--output`) | – |
| `--max-chars <CHARS>` | Längere Kapitel ohne ihre Unterkapitel laden | `--max-chars 100000` |

Server-Optionen, vor oder nach dem Unterbefehl:

| Option | Bedeutung | Standard |
| :--- | :--- | :--- |
| `--vault <PATH>` | Vault mit dem Index von `md-indexer`; Umgebung `LM_VAULT` | das aktuelle Verzeichnis |
| `--db <FILE>` | Diese Indexdatei statt der des Vaults verwenden | – |
| `--server <PROGRAM>` | Programm des MCP-Servers; Umgebung `LM_MD_MCP` | `md-mcp` |
| `--timeout <SECONDS>` | Sekunden für jede Antwort des Servers (1 bis 86400) | `--timeout 300` |

`search` nutzt die Syntax von FTS5; Sonderzeichen wie `"C++"` müssen in Anführungszeichen,
sonst meldet der Server einen Syntaxfehler. Die Volltextsuche nennt nur Dokumente und
liefert höchstens 20 Treffer; `retrieve` nennt Kapitel. Die Ausgabedatei muss auf `.md`
enden, ihr Verzeichnis muss existieren, und eine vorhandene Datei wird nur mit `--force`
überschrieben. Die Modell-Optionen (`--models-dir`, `--model`) haben keine Wirkung:
`lm-vault` lädt kein Modell und liest keine Texteingabe; `--lang` gibt es hier nicht und
wird mit Parameterfehler und Exit-Code 2 abgelehnt. Einzelheiten und die Hinweise beim
Kapitelladen stehen in [Vault durchsuchen](../how-to/search-vault_de.md).

Die Ausgabeformate und Exit-Codes stehen im [JSON-Contract](json-contract_de.md).

## lm-audit

`lm-audit` prüft Dateien, Verzeichnisse oder stdin rein lesend gegen deklarative
TOML-Policies ([ADR 0005](../adr/0005-lm-audit-policy-scanner_de.md)). `rules` und `scan`
brauchen kein Modell; `review` führt zuerst Phase 1 aus und prüft anschließend semantisch
mit dem lokalen Modell.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `rules` | `--policy <FILE>` (Umgebung `LM_POLICIES`) | eingebaute Policies |
| `scan` | `[PATHS...]`, `--stdin`, `--policy <FILE>`, `--min-severity <critical\|high\|medium\|low>` | eingebaute Policies, `--min-severity low` |
| `review` | `[FILE]`, `--policy <FILE>`, `--min-severity <critical\|high\|medium\|low>`, `--to <de\|en>` | eingebaute Policies, `--min-severity low`, `--to de` |
| `models` | – | – |

Gefundene Policy-Verstöße sind reguläre Ergebnisse (`status: "ok"`, Exit-Code `0`);
Skripte werten `data.summary` aus. Verzeichnis-Scans überspringen Symlinks, Binärdateien,
Dateien über 2 MiB sowie `.git`, `target`, `node_modules` und `.sbom`.

## diagram-gen

`diagram-gen` erzeugt Gantt- und Swimlane-Diagramme als SVG-Dateien. Es hat keine Unterbefehle,
braucht kein Modell und folgt nicht dem JSON-Contract
([ADR 0004](../adr/0004-diagram-gen-standalone-binary_de.md)). Gleiche Eingaben ergeben immer
dieselbe Datei.

| Option | Bedeutung | Vorgabe |
| :--- | :--- | :--- |
| `--input`, `-i <FILE>` | Diese Datei lesen; entweder sie oder `--stdin` ist Pflicht | – |
| `--stdin` | Die Eingabe von `stdin` lesen | – |
| `--format <auto\|json\|pipe>` | Eingabeformat; `auto` erkennt JSON an der führenden `{` | `--format auto` |
| `--type <gantt\|swimlane>` | Diagrammtyp; hat Vorrang vor dem Typ in der Eingabe | – |
| `--today <YYYY-MM-DD>` | Diesen Tag im Gantt-Diagramm markieren; hat Vorrang vor dem Datum in der Eingabe | – |
| `--out`, `-o <FILE.svg>` | Diese Datei atomar schreiben; entweder sie oder `--stdout` ist Pflicht | – |
| `--stdout` | Das SVG nach `stdout` schreiben | – |
| `--check` | Nichts schreiben, nur die Datei aus `--out` mit der Eingabe vergleichen | – |
| `--json` | Den Status als JSON ausgeben, mit `file`, `type`, `status` (`written`, `ok`, `drift`) und `bytes` oder `reason` | – |

Exit-Codes: `0` Erfolg, `1` bei `--check`, wenn die Datei fehlt oder veraltet ist, `2` Fehler.

Die Pipe-Kurzsyntax beschreibt je Zeile eine Aufgabe oder einen Schritt:

```sh
diagram-gen --stdin --out plan.svg <<'EOF'
# type: gantt
# title: CRM Migration
2026-01-12 | 2w | Discovery | phase=Setup | focal
2026-01-26 | 1m | Migration | phase=Build
2026-03-05 | 0d | Go-Live   | phase=Launch | milestone
EOF

diagram-gen --stdin --out flow.svg <<'EOF'
# type: swimlane
# title: Release
# lanes: Product, Engineering
Product     | s1 | Approve scope | 1d | -> s2:Spec
Engineering | s2 | Build & test  | 2w | -> s3:RC1!focal
Product     | s3 | Sign off      | 1d
EOF
```

- **Gantt:** `start | dauer | text`, danach wahlweise `phase=…`, `focal`, `milestone`. Dauern sind
  Kalendertage (`d`), Wochen (`w`) oder Kalendermonate (`m`, höchstens bis zum letzten Tag des
  Monats); `0d` ist ein Meilenstein.
- **Swimlane:** `lane | id | text`, danach wahlweise eine Dauer, `focal` und Übergänge
  `-> ziel[:label][!focal]`, durch Kommas getrennt. Der Ablauf darf keinen Zyklus enthalten.
- **Kopfzeilen:** `# type:`, `# title:`, `# subtitle:`, `# today:` und `# lanes:`.

Im JSON heißen die Kopffelder genauso. Ein Gantt-Diagramm hat eine Liste `tasks` mit `start`,
`duration`, `text`, `phase`, `focal` und `milestone`, eine Swimlane eine Liste `steps` mit `id`,
`lane`, `text`, `duration`, `focal` und `next`. `next` enthält Ziel-IDs oder Objekte mit `to`,
`label` und `focal`.
