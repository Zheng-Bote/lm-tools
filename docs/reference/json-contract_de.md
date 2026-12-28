# JSON-Contract

> [English](json-contract.md) | Deutsch

Mit `--json` schreibt jeder Aufruf eines `lm-*`-Werkzeugs genau ein JSON-Objekt auf stdout, auch bei Fehlern und
falschen Parametern. Ausgenommen ist `diagram-gen`
([ADR 0004](../adr/0004-diagram-gen-standalone-binary_de.md)). Die Regel steht in [ADR 0002](../adr/0002-json-contract_de.md), das
Schema in [`docs/contract/envelope.v1.schema.json`](../contract/envelope.v1.schema.json).
Der Code liegt in `crates/lm-core/src/contract.rs`.

## Umschlag

Alle Felder sind immer vorhanden; nicht Zutreffendes ist `null`.

| Feld | Typ | Bedeutung |
| :--- | :--- | :--- |
| `contract` | Zeichenkette | Immer `lm-tools/v1`; steigt nur bei inkompatiblen Änderungen |
| `tool` | Zeichenkette | Name des Werkzeugs, zum Beispiel `lm-text` |
| `tool_version` | Zeichenkette | Version des Werkzeugs, derzeit `0.3.0` |
| `command` | Zeichenkette oder `null` | Unterbefehl; `null`, wenn schon die Parameter ungültig waren |
| `status` | `ok` oder `error` | Erfolg oder Fehler |
| `data` | Objekt oder `null` | Ergebnis; bei Fehlern `null`, immer ein Objekt, nie ein nackter Wert |
| `error` | Objekt oder `null` | `{"code": …, "message": …}`; bei Erfolg `null` |
| `warnings` | Liste von Zeichenketten | Hinweise, leer wenn keine |
| `meta` | Objekt | `model` (Dateiname oder `null`), `language` (`de`, `en` oder `null`), `duration_ms` (ganze Zahl ≥ 0) |

`error.code` ist maschinenlesbar und stabil: `usage`, `input`, `model`, `generation`,
`external` oder `internal`. `error.message` ist für Menschen. Neue Felder in `data` sind
kompatibel; Nutzer müssen unbekannte Felder dort ignorieren.

`--help` und `--version` geben immer Klartext aus. Ohne `--json` erscheinen Fehler als
`error: …` und Hinweise als `note: …` auf stderr, auch
Parameterfehler. Mit `--json` stehen Hinweise nur im Feld `warnings`. Ein geschlossenes Rohr (`| head`) ist kein Fehler.
Auch Parameterfehler folgen mit `--json` dem Contract: `command` ist dann `null`,
`error.code` ist `usage`.

## Fehlercodes und Exit-Codes

Die Exit-Codes gelten auch ohne `--json`.

| `error.code` | Exit-Code | Bedeutung |
| :--- | ---: | :--- |
| `internal` | 1 | unerwarteter Fehler |
| `usage` | 2 | falsche Parameter |
| `input` | 3 | Eingabe fehlt, ist leer oder nicht lesbar |
| `model` | 4 | kein passendes Modell oder es lässt sich nicht laden |
| `generation` | 5 | Fehler bei der Texterzeugung oder beim Auslesen der Modellantwort |
| `external` | 6 | ein Programm (`git`, `gh`) oder ein Dienst im Netz ist gescheitert |

## `data` je Befehl

| Befehl | `data` |
| :--- | :--- |
| `lm-text summarize` | `summary` |
| `lm-text translate` | `translation`, `from`, `to` |
| `lm-text tag` | `tags` |
| `lm-text categorize` | `category` |
| `lm-text extract` | `extracted` |
| `lm-log stats` | `lines`, `entries`, `first_timestamp`, `last_timestamp`, `levels`, `groups`, `groups_total`, `anomalies` |
| `lm-log report` | wie `stats`, dazu `report`, `unverified_numbers` |
| `lm-db info` | `type`, `library_version`, `size_bytes`, `encoding`, `journal_mode`, `user_version`, `tables` (mit `--stats` erhält jede Spalte `stats`), `views`, `indexes` |
| `lm-db query` | `sql`, `columns`, `rows`, `truncated` |
| `lm-db ask` | `sql`, `columns`, `rows`, `truncated`; mit `--dry-run` nur `sql` |
| `lm-db report` | wie `query`, dazu `report`, `unverified_numbers` |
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
| `lm-route route` | `route`, `agent`, `source` (`rule` oder `model`); mit `--explain` dazu `confidence`, `reason` |
| `lm-route matrix` | `routes` |
| `lm-vault search`, `lm-vault retrieve` | `query`, `results`, `chapters` (`null`, wenn keine Kapitel geladen wurden), `output` (`null`, wenn keine Kapitel gespeichert wurden) |
| `lm-vault ask` | `question`, `found`, `answer` (`null`, wenn nichts Belegbares gefunden wurde), `quotes` (`quote`, `path`, `heading`, `result`), `sources` |
| `lm-audit rules` | `rules` |
| `lm-audit scan` | `findings`, `summary` (`files_scanned`, `total`, `by_severity`) |
| `lm-audit review` | `findings`, `semantic_findings`, `summary` |
| `models` (alle außer `lm-models`) | `hardware`, `memory_budget_bytes`, `models`, `selected`, `hint` |

## Beispiele

Erfolgreicher Abruf, gekürzt aus einer echten Ausgabe:

```json
{
  "contract": "lm-tools/v1",
  "tool": "lm-web",
  "tool_version": "0.3.0",
  "command": "fetch",
  "status": "ok",
  "data": {
    "markdown": "This domain is for use in documentation examples without needing permission. This is not a service; avoid relying on it for testing and monitoring purposes.",
    "title": "Example Domain",
    "url": "https://example.com/"
  },
  "error": null,
  "warnings": [],
  "meta": {
    "model": null,
    "language": "en",
    "duration_ms": 124
  }
}
```

Fehlende Eingabedatei mit `--json` (Exit-Code 3):

```json
{
  "contract": "lm-tools/v1",
  "tool": "lm-text",
  "tool_version": "0.3.0",
  "command": "summarize",
  "status": "error",
  "data": null,
  "error": {
    "code": "input",
    "message": "/gibt/es/nicht: No such file or directory (os error 2)"
  },
  "warnings": [],
  "meta": {
    "model": null,
    "language": null,
    "duration_ms": 0
  }
}
```

Unbekannter Unterbefehl ohne `--json` (Exit-Code 2):

```text
error: unrecognized subcommand 'nichts'

Usage: lm-text [OPTIONS] <COMMAND>

For more information, try '--help'.
```

Siehe auch [In Skripten nutzen](../how-to/use-in-scripts_de.md).
