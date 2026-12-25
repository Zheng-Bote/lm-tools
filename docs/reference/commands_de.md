# Befehle und Optionen

[English](commands.md) | Deutsch

Alle sieben Werkzeuge sind eigenständige Programme. Sie teilen die globalen Optionen und
haben zusätzlich eine `help`-Unterhilfe (`--help` / `-h`). Die Version (`--version` / `-V`)
geben sie im Klartext aus, auch mit `--json`.

## Gemeinsame Optionen

Diese Optionen akzeptiert jedes Werkzeug vor oder nach dem Unterbefehl:

| Option | Wert | Bedeutung |
| :--- | :--- | :--- |
| `--models-dir <PFAD>` | Verzeichnis | Verzeichnis mit GGUF-Modellen, wird rekursiv durchsucht; Umgebung `LM_MODELS_DIR` |
| `--model <DATEI>` | Datei | Genau diese GGUF-Datei verwenden, umgeht die Auswahl |
| `--lang <SPRACHE>` | `de`, `en` | Sprache der Eingabe, sonst wird sie erkannt |
| `--json` | – | Ausgabe im einheitlichen JSON-Contract `lm-tools/v1` |
| `-v`, `--verbose` | – | Meldungen von llama.cpp auf stderr zeigen |
| `-h`, `--help` | – | Hilfe |
| `-V`, `--version` | – | Version (nur auf Werkzeug-Ebene) |

Ohne Dateiangabe lesen Befehle mit optionalem `[FILE]` `stdin` (`lm-text`-Aufgaben,
`lm-log`, `lm-git issue`, `lm-route route`). Ist `stdin` ein Terminal, erscheint vorher
der Hinweis „Lese von stdin, Ende mit Strg-D“ auf stderr. `--lang` wirkt, wo eine
Texteingabe gelesen wird; die Sprache von Berichten, Entwürfen und Übersetzungen steuert
`--to`. Der Befehl `models` ist bei allen Werkzeugen außer `lm-models` vorhanden und
zeigt Hardware, gefundene Modelle und Auswahl; er braucht kein Modell.

## lm-text

`lm-text` fasst Texte zusammen, übersetzt sie, vergibt Schlagwörter und ordnet Kategorien
zu.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `summarize` | `[FILE]` | Datei oder stdin |
| `translate` | `[FILE]`, `--to <de\|en>` | Zielsprache ohne Angabe: die jeweils andere |
| `tag` | `[FILE]`, `--max <MAX>` (1 bis 5) | `--max 5` |
| `categorize` | `[FILE]`, `--categories <KATEGORIEN>` (Pflicht, Komma-getrennt, mindestens zwei verschiedene) | – |
| `models` | – | – |

## lm-log

`lm-log` wertet Logs aus. `stats` braucht kein Modell, `report` erzeugt einen Bericht mit
dem Modell.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `stats` | `[FILE]`, `--top <TOP>` | `--top 20` |
| `report` | `[FILE]`, `--top <TOP>`, `--to <de\|en>` | `--top 10`, `--to de` |
| `models` | – | – |

## lm-db

`lm-db` untersucht SQLite-Datenbanken nur lesend. `info` und `query` brauchen kein Modell,
`ask` und `report` nutzen es.

| Befehl | Argumente und eigene Optionen | Standard |
| :--- | :--- | :--- |
| `info` | `<DATABASE>` | – |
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
| `pr` | `--create` (schließt `--update` aus), `--update <NUMMER>`, `--base <BASE>`, `--draft` (braucht `--create`), `--to <de\|en>` | Zielbranch ohne Angabe: der Hauptbranch; `--to de` |
| `issue` | `[FILE]`, `--create`, `--update <NUMMER>`, `--to <de\|en>` | Datei oder stdin; `--to de` |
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
| `route` | `[FILE]`, `--matrix <DATEI>` (Umgebung `LM_ROUTES`) | eingebaute Matrix |
| `matrix` | `--matrix <DATEI>` (Umgebung `LM_ROUTES`) | eingebaute Matrix |
| `models` | – | – |

Die Matrixdatei ist TOML mit `[[route]]`-Einträgen und den Feldern `name`, `description`
und `agent`. Alle drei Felder werden getrimmt und dürfen nicht leer sein; unbekannte Felder
sind ein Fehler, es braucht mindestens zwei Einträge und jeder `name` muss eindeutig sein.
Die eingebaute Matrix enthält:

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

Die Ausgabeformate und Exit-Codes stehen im [JSON-Contract](json-contract_de.md).
