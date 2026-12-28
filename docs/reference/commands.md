# Commands and Options

> English | [Deutsch](commands_de.md)

All ten tools are standalone programs. All except [`diagram-gen`](#diagram-gen) share the global
options and also have a `help` helper (`--help` / `-h`). They output the version (`--version` / `-V`)
in plain text, even with `--json`.

## Common Options

Every tool except `diagram-gen` accepts these options before or after the subcommand:

| Option | Value | Meaning |
| :--- | :--- | :--- |
| `--models-dir <PATH>` | Directory | Directory with GGUF models, searched recursively; environment `LM_MODELS_DIR` |
| `--model <FILE>` | File | Use exactly this GGUF file, bypasses selection |
| `--json` | – | Output in the unified JSON contract `lm-tools/v1` |
| `-v`, `--verbose` | – | Show llama.cpp messages on stderr |
| `-h`, `--help` | – | Help |
| `-V`, `--version` | – | Version (tool level only) |

Without a file argument, commands with an optional `[FILE]` read `stdin` (`lm-text` tasks,
`lm-log`, `lm-git issue`, `lm-route route`). If `stdin` is a terminal, the notice
`Reading from stdin, end with Ctrl-D` appears on stderr before. `--lang <LANGUAGE>` (`de`, `en`)
sets the language of the input, which is otherwise detected. It exists only for `lm-text` and
`lm-web` (except `models`), `lm-git issue`, and `lm-route route`, and follows the subcommand;
other commands reject it with a usage error and exit code 2. The language of reports, drafts, and translations is
controlled by `--to`. The `models` command is available in all tools except `lm-models` and shows hardware, found models, and selection; it does not need a model.
Commands that pass untrusted external text to a model (`lm-text` tasks, `lm-web summarize`
and `ask`, `lm-log report`, `lm-route route`, and `lm-git issue`) scan the input for
common prompt-injection patterns and emit a warning on matches; passing `--strict-input`
rejects matching inputs before loading a model (exit code 3).

## lm-text

`lm-text` summarizes texts, translates them, assigns tags, assigns categories, and
extracts structured JSON matching a schema.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `summarize` | `[FILE]` | File or stdin |
| `translate` | `[FILE]`, `--to <de\|en>` | Target language without value: the respective other |
| `tag` | `[FILE]`, `--max <MAX>` (1 to 5) | `--max 5` |
| `categorize` | `[FILE]`, `--categories <CATEGORIES>` (required, comma-separated, at least two different) | – |
| `extract` | `[FILE]`, `--schema <FILE>` (required, JSON object ≤ 64 KiB, no external `$ref`), `--max-tokens <N>` (64 to 4096) | `--max-tokens 1024` |
| `models` | – | – |

## lm-log

`lm-log` evaluates logs. `stats` does not need a model; `report` generates a report with the
model.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `stats` | `[FILE]`, `--top <TOP>`, `--bucket <SECONDS>` (60 to 86400) | `--top 20`, `--bucket 60` |
| `report` | `[FILE]`, `--top <TOP>`, `--bucket <SECONDS>` (60 to 86400), `--to <de\|en>` | `--top 10`, `--bucket 60`, `--to de` |
| `models` | – | – |

## lm-db

`lm-db` examines SQLite databases read-only. `info` and `query` do not need a model;
`ask` and `report` use it.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `info` | `<DATABASE>`, `--stats`, `--table <NAME>` (requires `--stats`) | – |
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
| `pr` | `--create` (excludes `--update`), `--update <NUMBER>`, `--base <BASE>`, `--draft` (requires `--create`), `--to <de\|en>` | target branch without value: the main branch; `--to de` |
| `issue` | `[FILE]`, `--create`, `--update <NUMBER>`, `--to <de\|en>` | file or stdin; `--to de` |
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
| `route` | `[FILE]`, `--matrix <FILE>` (environment `LM_ROUTES`), `--explain`, `--no-fast-path` | built-in matrix |
| `matrix` | `--matrix <FILE>` (environment `LM_ROUTES`) | built-in matrix |
| `models` | – | – |

The matrix file is TOML with `[[route]]` entries and the fields `name`, `description`,
and `agent`, plus an optional `patterns` list of Rust regular expressions (at most 64 per
route, 256 characters each) for a deterministic fast path without loading a model. If
exactly one route's `patterns` matches the prompt (and `--no-fast-path` is not set), that
route is returned immediately (`source: "rule"`); if none or several match, the model
decides (`source: "model"`). With `--explain`, `route` additionally returns `confidence`
(`high`, `medium`, `low`) and a short English `reason`. All required fields are trimmed and
must not be empty; unknown fields are an error, at least two entries are required, and every
`name` must be unique. The built-in matrix contains no `patterns`:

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

The same matrix as a TOML file, for example `routes.toml`, as a starting point for your own.
Your own file replaces the built-in matrix completely:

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

`agent` can be any name. To use and check the file:

```sh
lm-route matrix --matrix routes.toml
```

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

## lm-vault

`lm-vault` searches a Markdown vault that `md-indexer` has indexed, via the external
server `md-mcp`. `search` (fast full-text search) and `retrieve` (hybrid search, needs
Ollama) need no GGUF model; `ask` retrieves matching chapters and answers a question using
a local GGUF model with verified verbatim citations ([ADR 0006](../adr/0006-lm-vault-local-synthesis.md)).
The server opens the index read-only.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `search` | `<QUERY>`, the load options below | – |
| `retrieve` | `<QUESTION>`, `--scope-path <PATH>` (multiple), `--scope-tag <TAG>` (multiple), `--mode <ID>`, the load options below | – |
| `ask` | `<QUESTION>`, `--fts` (conflicts with `--scope-path`/`--scope-tag`/`--mode`), `--scope-path <PATH>`, `--scope-tag <TAG>`, `--mode <ID>`, `--limit <LIMIT>`, `--max-chars <CHARS>`, `--to <de\|en>` | `--limit 20`, `--max-chars 100000`, `--to de` |
| `models` | – | – |

The two commands share these load options:

| Option | Meaning | Default |
| :--- | :--- | :--- |
| `--limit <LIMIT>` | At most this many hits (1 to 100) | `--limit 20` |
| `--chapters` | Load the chapters of the hits in hit order and output them | – |
| `--output`, `-o <FILE.md>` | Load the chapters and save them in this Markdown file | – |
| `--force` | Overwrite an existing file (requires `--output`) | – |
| `--max-chars <CHARS>` | Load longer chapters without their subsections | `--max-chars 100000` |

Server options, before or after the subcommand:

| Option | Meaning | Default |
| :--- | :--- | :--- |
| `--vault <PATH>` | Vault with the `md-indexer` index; environment `LM_VAULT` | the current directory |
| `--db <FILE>` | Use this index file instead of the vault's | – |
| `--server <PROGRAM>` | Program of the MCP server; environment `LM_MD_MCP` | `md-mcp` |
| `--timeout <SECONDS>` | Seconds to wait for each answer of the server (1 to 86400) | `--timeout 300` |

`search` uses the FTS5 syntax; special characters such as `"C++"` must be quoted, or
the server reports a syntax error. The full-text search names documents only and
returns at most 20 hits; `retrieve` names chapters. The output file must end in `.md`,
its directory must exist, and an existing file is overwritten only with `--force`. The
model options (`--models-dir`, `--model`) have no effect: `lm-vault` loads no model and
reads no text input; `--lang` does not exist here and is rejected with a usage error and
exit code 2. Details and the notices when loading chapters are in
[Search the Vault](../how-to/search-vault.md).

The output formats and exit codes are in the [JSON Contract](json-contract.md).

## lm-audit

`lm-audit` scans files, directories, or stdin read-only against declarative TOML policies
([ADR 0005](../adr/0005-lm-audit-policy-scanner.md)). `rules` and `scan` need no model;
`review` runs Phase 1 first and then invokes the local model for semantic checks.

| Command | Arguments and Own Options | Default |
| :--- | :--- | :--- |
| `rules` | `--policy <FILE>` (environment `LM_POLICIES`) | built-in policies |
| `scan` | `[PATHS...]`, `--stdin`, `--policy <FILE>`, `--min-severity <critical\|high\|medium\|low>` | built-in policies, `--min-severity low` |
| `review` | `[FILE]`, `--policy <FILE>`, `--min-severity <critical\|high\|medium\|low>`, `--to <de\|en>` | built-in policies, `--min-severity low`, `--to de` |
| `models` | – | – |

Findings are normal successful scan results (`status: "ok"`, exit code `0`); scripts
evaluate `data.summary`. Directory scans skip symlinks, binary files, files larger than
2 MiB, and `.git`, `target`, `node_modules`, and `.sbom`.

## diagram-gen

`diagram-gen` creates Gantt and swimlane diagrams as SVG files. It has no subcommands, needs
no model, and does not follow the JSON contract
([ADR 0004](../adr/0004-diagram-gen-standalone-binary.md)). The same input always yields the
same file.

| Option | Meaning | Default |
| :--- | :--- | :--- |
| `--input`, `-i <FILE>` | Read this file; either this or `--stdin` is required | – |
| `--stdin` | Read the input from `stdin` | – |
| `--format <auto\|json\|pipe>` | Input format; `auto` recognizes JSON by the leading `{` | `--format auto` |
| `--type <gantt\|swimlane>` | Diagram type; overrides the type in the input | – |
| `--today <YYYY-MM-DD>` | Mark this day in a Gantt chart; overrides the date in the input | – |
| `--out`, `-o <FILE.svg>` | Write this file atomically; either this or `--stdout` is required | – |
| `--stdout` | Write the SVG to `stdout` | – |
| `--check` | Write nothing, only compare the file from `--out` with the input | – |
| `--json` | Print the status as JSON with `file`, `type`, `status` (`written`, `ok`, `drift`), and `bytes` or `reason` | – |

Exit codes: `0` success, `1` with `--check` if the file is missing or outdated, `2` error.

The pipe syntax describes one task or one step per line:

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

- **Gantt:** `start | duration | text`, then optionally `phase=…`, `focal`, `milestone`. Durations
  are calendar days (`d`), weeks (`w`), or calendar months (`m`, at most the last day of the
  month); `0d` is a milestone.
- **Swimlane:** `lane | id | text`, then optionally a duration, `focal`, and transitions
  `-> target[:label][!focal]`, separated by commas. The flow must not contain a cycle.
- **Header lines:** `# type:`, `# title:`, `# subtitle:`, `# today:`, and `# lanes:`.

In JSON, the header fields have the same names. A Gantt chart has a list `tasks` with `start`,
`duration`, `text`, `phase`, `focal`, and `milestone`; a swimlane has a list `steps` with `id`,
`lane`, `text`, `duration`, `focal`, and `next`. `next` contains target ids or objects with
`to`, `label`, and `focal`.
