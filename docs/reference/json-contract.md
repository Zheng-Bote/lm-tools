# JSON Contract

> English | [Deutsch](json-contract_de.md)

With `--json`, every call of an `lm-*` tool writes exactly one JSON object to stdout, even on errors and
invalid parameters. `diagram-gen` is exempt
([ADR 0004](../adr/0004-diagram-gen-standalone-binary.md)). The rule is in [ADR 0002](../adr/0002-json-contract.md), the
schema in [`docs/contract/envelope.v1.schema.json`](../contract/envelope.v1.schema.json).
The code is in `crates/lm-core/src/contract.rs`.

## Envelope

All fields are always present; non-applicable ones are `null`.

| Field | Type | Meaning |
| :--- | :--- | :--- |
| `contract` | String | Always `lm-tools/v1`; changes only on incompatible changes |
| `tool` | String | Name of the tool, for example `lm-text` |
| `tool_version` | String | Version of the tool, currently `0.3.0` |
| `command` | String or `null` | Subcommand; `null` if the parameters were already invalid |
| `status` | `ok` or `error` | Success or error |
| `data` | Object or `null` | Result; on errors `null`, always an object, never a bare value |
| `error` | Object or `null` | `{"code": …, "message": …}`; on success `null` |
| `warnings` | List of strings | Notices, empty if none |
| `meta` | Object | `model` (file name or `null`), `language` (`de`, `en`, or `null`), `duration_ms` (integer ≥ 0) |

`error.code` is machine-readable and stable: `usage`, `input`, `model`, `generation`,
`external`, or `internal`. `error.message` is for humans. New fields in `data` are
compatible; users must ignore unknown fields there.

`--help` and `--version` always output plain text. Without `--json`, errors appear as
`error: …` and notices as `note: …` on stderr, including parameter errors.
With `--json`, notices are only in the `warnings` field. A closed
pipe (`| head`) is not an error.
Parameter errors with `--json` also follow the contract: `command` is then `null`,
`error.code` is `usage`.

## Error Codes and Exit Codes

The exit codes also apply without `--json`.

| `error.code` | Exit Code | Meaning |
| :--- | ---: | :--- |
| `internal` | 1 | unexpected error |
| `usage` | 2 | invalid parameters |
| `input` | 3 | input is missing, empty, or unreadable |
| `model` | 4 | no matching model or it cannot be loaded |
| `generation` | 5 | error during text generation or when parsing the model response |
| `external` | 6 | a program (`git`, `gh`) or a network service failed |

## `data` per Command

| Command | `data` |
| :--- | :--- |
| `lm-text summarize` | `summary` |
| `lm-text translate` | `translation`, `from`, `to` |
| `lm-text tag` | `tags` |
| `lm-text categorize` | `category` |
| `lm-text extract` | `extracted` |
| `lm-log stats` | `lines`, `entries`, `first_timestamp`, `last_timestamp`, `levels`, `groups`, `groups_total`, `anomalies` |
| `lm-log report` | like `stats`, plus `report`, `unverified_numbers` |
| `lm-db info` | `type`, `library_version`, `size_bytes`, `encoding`, `journal_mode`, `user_version`, `tables` (with `--stats` each column adds `stats`), `views`, `indexes` |
| `lm-db query` | `sql`, `columns`, `rows`, `truncated` |
| `lm-db ask` | `sql`, `columns`, `rows`, `truncated`; with `--dry-run` only `sql` |
| `lm-db report` | like `query`, plus `report`, `unverified_numbers` |
| `lm-git diff` | `summary`, `files` |
| `lm-git commit-message`, `pr`, `issue` | `title`, `body`, `url` |
| `lm-git branch-create`, `branch-delete` | `branch` |
| `lm-git push` | `branch`, `commit` |
| `lm-git pull` | `before`, `after` |
| `lm-models list` | `hardware`, `models` |
| `lm-models download` | `name`, `repository`, `path`, `files`, `size_bytes`, `status` (`planned`, `downloaded`, `present`) |
| `lm-web fetch` | `url`, `title`, `markdown` |
| `lm-web summarize` | `url`, `title`, `summary` |
| `lm-web ask` | `url`, `title`, `found`, `answer` (`null` when the page contains nothing about it), `quotes` (supporting passages) |
| `lm-route route` | `route`, `agent`, `source` (`rule` or `model`); with `--explain` also `confidence`, `reason` |
| `lm-route matrix` | `routes` |
| `lm-vault search`, `lm-vault retrieve` | `query`, `results`, `chapters` (`null` unless chapters are loaded), `output` (`null` unless chapters are saved) |
| `lm-vault ask` | `question`, `found`, `answer` (`null` when nothing verifiable was found), `quotes` (`quote`, `path`, `heading`, `result`), `sources` |
| `lm-audit rules` | `rules` |
| `lm-audit scan` | `findings`, `summary` (`files_scanned`, `total`, `by_severity`) |
| `lm-audit review` | `findings`, `semantic_findings`, `summary` |
| `models` (all except `lm-models`) | `hardware`, `memory_budget_bytes`, `models`, `selected`, `hint` |

## Examples

Successful fetch, abridged from real output:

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

Missing input file with `--json` (exit code 3):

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

Unknown subcommand without `--json` (exit code 2):

```text
error: unrecognized subcommand 'nichts'

Usage: lm-text [OPTIONS] <COMMAND>

For more information, try '--help'.
```

See also [Use in Scripts](../how-to/use-in-scripts.md).
