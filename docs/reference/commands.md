# Commands and Options

English | [Deutsch](commands_de.md)

All seven tools are standalone programs. They share the global options and
also have a `help` helper (`--help` / `-h`). They output the version (`--version` / `-V`)
in plain text, even with `--json`.

## Common Options

Every tool accepts these options before or after the subcommand:

| Option | Value | Meaning |
| :--- | :--- | :--- |
| `--models-dir <PFAD>` | Directory | Directory with GGUF models, searched recursively; environment `LM_MODELS_DIR` |
| `--model <DATEI>` | File | Use exactly this GGUF file, bypasses selection |
| `--lang <SPRACHE>` | `de`, `en` | Language of the input, otherwise it is detected |
| `--json` | – | Output in the unified JSON contract `lm-tools/v1` |
| `-v`, `--verbose` | – | Show llama.cpp messages on stderr |
| `-h`, `--help` | – | Help |
| `-V`, `--version` | – | Version (tool level only) |

Without a file argument, commands with an optional `[FILE]` read `stdin` (`lm-text` tasks,
`lm-log`, `lm-git issue`, `lm-route route`). If `stdin` is a terminal, the notice
„Lese von stdin, Ende mit Strg-D“ (reading from stdin, end with Ctrl-D) appears on stderr before. `--lang` applies where a
text input is read; the language of reports, drafts, and translations is controlled by
`--to`. The `models` command is available in all tools except `lm-models` and
shows hardware, found models, and selection; it does not need a model.

## lm-text

`lm-text` summarizes texts, translates them, assigns tags, and assigns categories.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `summarize` | `[FILE]` | File or stdin |
| `translate` | `[FILE]`, `--to <de\|en>` | Target language without value: the respective other |
| `tag` | `[FILE]`, `--max <MAX>` (1 to 5) | `--max 5` |
| `categorize` | `[FILE]`, `--categories <KATEGORIEN>` (required, comma-separated, at least two different) | – |
| `models` | – | – |

## lm-log

`lm-log` evaluates logs. `stats` does not need a model; `report` generates a report with the
model.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `stats` | `[FILE]`, `--top <TOP>` | `--top 20` |
| `report` | `[FILE]`, `--top <TOP>`, `--to <de\|en>` | `--top 10`, `--to de` |
| `models` | – | – |

## lm-db

`lm-db` examines SQLite databases read-only. `info` and `query` do not need a model;
`ask` and `report` use it.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `info` | `<DATABASE>` | – |
| `query` | `<DATABASE> <SQL>`, `--limit <LIMIT>` | `--limit 100` |
| `ask` | `<DATABASE> <QUESTION>`, `--limit <LIMIT>`, `--dry-run` | `--limit 100` |
| `report` | `<DATABASE> <SQL>`, `--limit <LIMIT>`, `--to <de\|en>` | `--limit 100`, `--to de` |
| `models` | – | – |

## lm-git

`lm-git` works with `git` and `gh`. `branch-create`, `branch-delete`, `push`, and `pull`
do not need a model; `diff`, `commit-message`, `pr`, and `issue` use it.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `diff` | `--staged` (excludes `--base`), `--base <BASE>`, `--to <de\|en>` | without `--base`/`--staged`: all uncommitted changes |
| `commit-message` | `--to <de\|en>` | `--to de` |
| `pr` | `--create` (excludes `--update`), `--update <NUMMER>`, `--base <BASE>`, `--draft` (requires `--create`), `--to <de\|en>` | target branch without value: the main branch; `--to de` |
| `issue` | `[FILE]`, `--create`, `--update <NUMMER>`, `--to <de\|en>` | file or stdin; `--to de` |
| `branch-create` | `<NAME>` | – |
| `branch-delete` | `<NAME>` | – |
| `push` | `--allow-default` | main branch only with `--allow-default` |
| `pull` | – | fast-forward only |
| `models` | – | – |

## lm-models

`lm-models` lists the catalog and downloads models from Hugging Face.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `list` | – | works also without model directory |
| `download` | `[NAME]`, `--quant <QUANT>`, `--dry-run` | without name: the model recommended for the hardware; without `--quant`: the matching file |

## lm-route

`lm-route` assigns a prompt to a category and an agent. It only recommends and
executes nothing.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `route` | `[FILE]`, `--matrix <DATEI>` (environment `LM_ROUTES`) | built-in matrix |
| `matrix` | `--matrix <DATEI>` (environment `LM_ROUTES`) | built-in matrix |
| `models` | – | – |

The matrix file is TOML with `[[route]]` entries and the fields `name`, `description`,
and `agent`. All three fields are trimmed and must not be empty; unknown fields
are an error, at least two entries are required, and every `name` must be unique.
The built-in matrix contains:

| Name | Description | Agent |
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

`lm-web` loads websites and converts the main content to Markdown. `fetch` does not need a
model; `summarize` and `ask` use it.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `fetch` | `<URL>`, `--js`, `--allow-local` | `http://` or `https://`; public addresses |
| `summarize` | `<URL>`, `--js`, `--allow-local`, `--to <de\|en>` | `--to de` |
| `ask` | `<URL> <QUESTION>`, `--js`, `--allow-local`, `--to <de\|en>` | `--to de` |
| `models` | – | – |

`--js` loads the page with Chromium instead of the simple HTTP fetch. `--allow-local`
allows local and private addresses. Details on behavior and protection limits
are in [Analyze Web Pages](../how-to/analyze-web-pages.md) and
[Security](../explanation/security.md#lm-web-address-protection).

The output formats and exit codes are in the [JSON Contract](json-contract.md).
