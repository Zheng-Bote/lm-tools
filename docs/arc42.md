# lm-tools: arc42 Architecture Documentation

> English | [Deutsch](arc42_de.md)

State: 2026-12-28, commit `58faba2`. The diagrams are labeled in English; the
explanations are here. Details on commands, models, and security are in the linked pages.

## 1. Introduction and Goals

`lm-tools` is a collection of ten command-line tools in Rust; nine `lm-*` tools work
with local GGUF language models (with model-free commands where no inference is needed),
and `diagram-gen` stands alone to draw Gantt and swimlane diagrams.
The tools cover texts, logs, SQLite databases,
Git/GitHub, model management, prompt routing, websites, Markdown vault search/synthesis,
and local policy audits. They are primarily intended for macOS
(Apple Silicon, Metal), secondarily for Linux (CPU); German and English are
supported.

The most important requirements:

- Model directory via parameter or environment, German and English, selection by
  hardware, RAM, and existing files, optional downloader.
- Summarize, translate, tag (at most five), categorize, and extract schema-conforming
  JSON from texts.
- Count, group, detect time-bucket anomalies, and report logs with numeric fact checking;
  inspect (with optional column profiling), query, and describe SQLite read-only;
  GitHub via `git` and `gh`; map prompts to an agent locally (with optional regex fast
  path and `--explain`).
- Search an indexed Markdown vault, load the chapters of the hits, and synthesize
  grounded answers with verbatim quotes (`lm-vault`, GGUF model loaded only for `ask`).
- Scan files or code deterministically against local TOML policies and run optional
  local semantic reviews (`lm-audit`).
- Create Gantt and swimlane diagrams offline as SVG (`diagram-gen`, without a model).
- Unified machine-readable output via JSON contract `lm-tools/v1` (except `diagram-gen`).

Important quality goals are security at the trust boundaries (read-only
database access, address protection during web retrieval, verified downloads), correctness of
outputs, clear errors with stable exit codes, easy maintainability through shared
crates, and portability. Measurements or benchmarks are not documented and are not
claimed here.

Stakeholders are the users of the tools, developers, and the owner of the
repository.

## 2. Constraints

**Technical**

- Rust, Edition 2024, workspace version `0.3.0`, license Apache-2.0, `publish = false`.
- No `unsafe`: the workspace lint sets `unsafe_code = "forbid"`.
- Inference with `llama-cpp-2` `=0.1.161`, on macOS with the `common` and
  `metal` features, otherwise with `common` and `openmp` (see
  [ADR 0001](adr/0001-inference-llama-cpp-2.md)). Only `lm-core::engine` knows the
  library; the rest uses the `Generator` trait.
- Local GGUF models, SQLite via `rusqlite` with `bundled`, `hooks`, and `limits`,
  HTML extraction via `dom_smoothie` and `htmd`, network via `ureq`, optional
  JavaScript loading via `chromiumoxide`.
- No service, no web interface, no OpenAPI interface. The interface is
  the command line and the JSON envelope in
  [docs/contract/envelope.v1.schema.json](contract/envelope.v1.schema.json).
- The model list `crates/lm-core/src/models.toml`, the routing matrix
  `crates/lm-route/src/routes.toml`, and the default policy set
  `crates/lm-audit/src/policies.toml` are compiled in.
- Configuration via environment variables: `LM_MODELS_DIR`, `LM_ROUTES`, `LM_VAULT`,
  `LM_MD_MCP`, `LM_POLICIES`.
- `lm-vault` needs the external server `md-mcp` from
  [md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher) in `PATH`
  and a vault indexed with `md-indexer`; the server opens the index read-only.
  `search` and `ask --fts` work without Ollama; `retrieve` and the default `ask` need
  Ollama for the vectors. `ask` loads a local GGUF model on demand
  ([ADR 0006](adr/0006-lm-vault-local-synthesis.md)).
- `cargo-deny` allows an allowlist of permissive licenses; MPL-2.0 is registered as an exception
  only for `cssparser`, `cssparser-macros`, `dtoa-short`, and `selectors` (via `dom_smoothie` in
  `lm-web`).

**Organizational**

- Every page exists in English (`<name>.md`) and German (`<name>_de.md`); diagrams
  are in English. There is no docs site and
  no documentation versioning.
- The project does not use sdd; there are no tech specs or PRDs. ADRs are in
  `docs/adr/`.
- Platform, test, and project status (Linux, `gh` stand-in, PostgreSQL, multi-GPU,
  `release-sbom`, Actions): see [Known Limitations](../README.md#known-limitations).

## 3. Context and Scope

Users invoke the CLI tools. The tools read and write local
files, download models from Hugging Face, manage GitHub via `git` and `gh`, retrieve
websites via HTTP or Chromium, and search a Markdown vault through the `md-mcp` server.
The boundary is shown by the D2 diagram:

![System context](architecture/00-system-context.svg)

The same participants and relationships from the perspective of the C4 System Context:

![System context C4](architecture/structurizr/SystemContext.svg)

Legend of the C4 diagram:

![C4 legend](architecture/structurizr/SystemContext-key.svg)

The D2 diagram shows channels and data types compactly; the Structurizr diagram separates
person, system in scope, and external systems with their relationships and technologies. The
participants and relationships are the same in both representations.

- **System in scope:** `lm-tools` with the nine `lm-*` tools `lm-text`, `lm-log`,
  `lm-db`, `lm-git`, `lm-models`, `lm-route`, `lm-web`, `lm-vault`, and `lm-audit`.
  `diagram-gen` also belongs to it, but only reads and writes local files and is
  therefore not shown in the diagrams.
- **Users:** a human at the command line or a script that calls the programs.
- **Local files:** GGUF models in the model directory, SQLite databases (read-only),
  log files, scanned source/config files, and TOML policy files. `lm-models` writes
  downloaded models into the model directory.
- **Hugging Face:** only download source for catalog models, always via HTTPS.
- **GitHub:** `lm-git` calls `git` and, for issues and pull requests, `gh` as child processes;
  writing happens only with `--create`, `--update`, or `push`.
- **Websites:** `lm-web` loads pages without a browser via `ureq` or with `--js` via
  Chromium, in protected mode always through a checking proxy.
- **md-mcp:** external server from
  [md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher), started as a
  child process by `lm-vault`; it opens the Markdown vault read-only. `retrieve` and
  default `ask` use Ollama for the vectors; `search` and `ask --fts` work without Ollama.

Technical interfaces: file paths and stdin/stdout/stderr, JSON on stdout, calls
to `git` and `gh`, JSON-RPC 2.0 over stdio to `md-mcp`, HTTPS to Hugging Face,
HTTP/HTTPS to websites, and SQLite files.
Details of website security are under
[lm-web Address Protection](explanation/security.md#lm-web-address-protection).

## 4. Solution Strategy

- **Shared core, thin tools.** `lm-core` contains hardware detection,
  model catalog, selection, inference, chunking, languages, shared tasks (`summarize`,
  `classify`, `extract`, `ask`), prompt-injection pre-scan (`guard`), numeric report
  verification (`verify`), and JSON contract. `lm-cli` bundles options, input, input
  guard checks, model loading, error handling, and output. The nine `lm-*` tool crates
  implement only their subcommands and tool-specific tasks.
- **Vault via an external server plus optional local synthesis.** `lm-vault search` and
  `retrieve` load no model; the `md-mcp` server searches and delivers documents read-only
  and `lm-vault` extracts the matching chapters ([ADR 0003](adr/0003-vault-search-via-md-mcp.md)).
  `lm-vault ask` loads a local GGUF model on demand via shared `lm-core::tasks::ask`
  (returning immediately without a model on zero hits/chapters)
  ([ADR 0006](adr/0006-lm-vault-local-synthesis.md)).
- **Two-phase policy scanning.** `lm-audit` separates deterministic static scanning
  (`rules`, `scan` without a model, safe bounded `std::fs` traversal) from optional local
  GGUF semantic review (`review`) ([ADR 0005](adr/0005-lm-audit-policy-scanner.md)).
- **Diagrams without the core.** `diagram-gen` depends on no other crate of the workspace,
  so its binary contains no llama.cpp. It replaces a Python program and keeps its options,
  exit codes, and output (ADR 0004).
- **Local inference behind a trait.** The `Generator` trait separates the tasks from
  `llama-cpp-2`; `LlamaEngine` is the implementation. Tasks are testable with a
  replacement generator without a model. The pinned version of the library is only
  in `crates/lm-core/src/engine.rs`.
- **One external format.** Every call with `--json` writes exactly one envelope
  `lm-tools/v1`; new `lm-*` tools define only their `data` (ADR 0002).
- **Security at the boundaries.** `lm-db` opens read-only and allows only read
  statements; `lm-web` checks addresses before every connection and uses a
  checking proxy for Chromium; `lm-models` checks file names, sizes, and SHA-256; prompts treat
  user text as data. Details under [Security](explanation/security.md).
- **Offline-capable documentation.** Diagrams are rendered SVGs without external
  resources; the sources are included.

## 5. Building Block View

The building blocks and dependencies:

![Crates and dependencies](architecture/01-crates-and-dependencies.svg)

- All nine `lm-*` tool crates depend on `lm-cli` and `lm-core`; `lm-cli` depends
  on `lm-core`. The shared crates are green, runtime dependencies dashed.
- `lm-core` uses `llama-cpp-2` for inference; only this crate includes the
  C++ library. `lm-db` uses `rusqlite`, `lm-web` uses `chromiumoxide`,
  `dom_smoothie`/`htmd`, and `ureq`, `lm-models` uses `ureq`, `lm-git` calls `git` and
  `gh` as processes, `lm-vault` talks to the `md-mcp` server over stdio, and `lm-audit`
  traverses local files with bounded `std::fs` plus `regex`/`toml`.
- Every `lm-*` tool crate implements its own subcommands and domain modules while
  sharing the `Cli` framework from `lm-cli` and common inference/verification tasks from
  `lm-core`.
- `diagram-gen` stands alone and is not shown in the diagram. It uses only `clap`,
  `serde_json`, and `tempfile`.
- Diagrams 02 and 03 in §6 show the flows; the exact options are in
  [Commands](reference/commands.md), the model rules in [Models](reference/models.md).

**Building Blocks in Detail**

| Building Block | Responsibility |
| :--- | :--- |
| `lm-core::hardware` | Detect RAM, cores, Metal/CPU; calculate memory budget; determine free space |
| `lm-core::catalog`, `lm-core::select` | Built-in catalog, suitability, GGUF search, split files, model and quantization selection |
| `lm-core::engine` | Chat template, prompt construction, context check, llama.cpp, JSON grammar, removing thinking block |
| `lm-core::chunk`, `lm-core::tasks`, `lm-core::language` | Lossless splitting, budgets, `summarize`, `classify` (incl. explained), `extract`, `ask`, language detection |
| `lm-core::guard`, `lm-core::verify` | Deterministic prompt-injection pre-scan heuristics and DE/EN report number verification |
| `lm-core::contract` | Envelope, error codes, exit codes, metadata |
| `lm-cli` | Global options, `Cli` trait, execution, reading stdin/file, `InputGuard`/`check_input`, detecting language, loading model, `models` output, prompt-eval regression suite (`tests/eval.rs`) |
| `lm-text` | Tasks `tag` and `translate`; subcommands for texts (`summarize`, `translate`, `tag`, `categorize`, `extract`) |
| `lm-log` | Log parsing (`parse`), grouping, time-bucket anomaly detection (`anomaly`), verified report (`report`) |
| `lm-db` | Read-only SQLite access and column profiling (`database`), SQL translation and verified report (`ask`) |
| `lm-git` | Git/gh calls (`repo`), drafts for commit, PR, and issue (`draft`) |
| `lm-models` | Catalog list, download selection, and Hugging Face access (`hub`) |
| `lm-route` | Routing matrix and optional regex fast path (`matrix`), assignment via `lm-core::tasks::classify` |
| `lm-web` | Address check (`address`), HTTP (`http`), Chromium (`browser`), checking proxy (`proxy`), extraction (`extract`), thin `ask` wrapper |
| `lm-vault` | MCP client (`mcp`), search and hit loading (`vault`), chapter mapping (`chapter`), grounded vault synthesis (`ask`) |
| `lm-audit` | Policy loader (`policy`, compiled-in `policies.toml`), bounded static scanner (`scan`), local semantic review (`review`) |
| `diagram-gen` | JSON and pipe syntax (`parser`), dates and durations (`date`), rendering (`gantt`, `swimlane`, `svg`) |

The load, main content, Markdown flow in `lm-web` comes from the project
Zheng-Bote/mcp-web-fetcher; the `md-mcp` server used by `lm-vault` comes
from the project Zheng-Bote/md_indexer-searcher.

## 6. Runtime View

### Text Tasks and Model Selection

![Text task flow](architecture/02-text-task-flow.svg)

- Text tasks read a file or stdin. `lm-cli` checks UTF-8, rejects empty text, determines
  the language if `--lang` is missing, and runs the deterministic prompt-injection
  pre-scan (`lm-core::guard`, emitting `warnings` by default or rejecting on
  `--strict-input` with exit code 3).
- If a command does not need a model, it goes directly to output: `models` in all
  `lm-*` tools except `lm-models`, `lm-models list` and `download`, `lm-log stats`,
  `lm-db info` and `query`, `lm-web fetch`, `lm-route matrix` (plus `route` when a
  single custom regex `patterns` rule matches), `lm-vault search` and `retrieve` (plus
  `ask` on zero hits/chapters), `lm-audit rules` and `scan`, and `lm-git branch-create`,
  `branch-delete`, `push`, and `pull`.
- Otherwise hardware is detected, the model directory is searched recursively, and the first
  matching catalog model within budget is selected; `--model` bypasses selection. Errors end in the
  error path with `error.code` and exit code.
- The engine loads the model, checks the chat template, and sets the context size.
  Long texts are split losslessly or condensed, then the model generates the
  response. Post-checks verify verbatim quotes (`lm-web ask`, `lm-vault ask`) and
  reported numbers (`lm-log report`, `lm-db report`) deterministically.
- Every success and every error ends in one output path: plain text or a JSON object
  with `warnings`, `meta`, and exit code. Details: [JSON Contract](reference/json-contract.md).

### Website Fetch and Address Protection

![lm-web fetch and address protection](architecture/03-lm-web-fetch-and-address-protection.svg)

- Address protection accepts only HTTP and HTTPS without credentials and, without
  `--allow-local`, checks all resolved IP addresses for public reachability.
- The HTTP path (`ureq`) uses a resolver in protected mode that checks every connection
  and every redirect again, and disables environment proxies.
- The Chromium path starts Chromium with a temporary profile and sandbox. Without
  `--allow-local`, every request of the browser, including for scripts, images, and
  redirects, runs through a local checking proxy. It checks the resolved addresses and
  reports `403` when blocked. With `--allow-local`, the proxy is omitted.
- If the main document is blocked, a redirect error results; blocked
  subresources do not invalidate an otherwise successful page.
- Both paths end in extraction (Readability, `htmd`, time and depth limits) and
  then in Markdown, summary, or answer. Details:
  [Security](explanation/security.md#lm-web-address-protection) and
  [Analyze Web Pages](how-to/analyze-web-pages.md).

## 7. Deployment View

`lm-tools` is a local command-line collection, not a server and not a container. The
ten programs are built from the workspace and installed to `~/.local/bin` (or
another `cargo install --root`). There is no database migration and no
deployment process.

For macOS on Apple Silicon, `scripts/release/macos.sh` builds the release files locally from the
last commit: the programs with license texts, one SBOM per program (CycloneDX and SPDX), and
checksums. The programs carry only an ad-hoc signature and are not notarized by Apple.

Runtime data is on the local machine:

- the model directory from `--models-dir` or `LM_MODELS_DIR` with GGUF files;
- downloaded models under `<model directory>/<lowercase catalog name>/`;
- SQLite databases that `lm-db` opens read-only;
- log files that `lm-log` reads; source/config files and TOML policy files that `lm-audit`
  reads read-only; websites are not stored permanently;
- the Markdown vault that `lm-vault` reads through `md-mcp`, which opens the index
  read-only; `lm-vault` stores nothing of its own except the chapter file given with
  `--output`.

The GitHub workflows under `.github/workflows/` are:

- `security.yml` on pull requests, pushes to `main`, weekly, and manually: Trivy
  (`vuln`, `secret`, `misconfig`), OSV Scanner, `cargo-audit`, `cargo-deny`, and
  `govulncheck` (only with `go.mod`); all Actions are pinned to commit SHAs.
- `release-sbom.yml` on published releases: generates CycloneDX and
  SPDX SBOMs with Trivy in `.sbom/`, attaches the files to the release, and afterward
  checks the CycloneDX file for HIGH/CRITICAL. SBOMs are never committed.

Neither workflow builds or tests the project; see
[Known Limitations](../README.md#known-limitations).

## 8. Crosscutting Concepts

**JSON Contract and Errors.** All tools except `diagram-gen` use `lm-core::contract` via `lm-cli`.
The envelope has fixed fields, `data` is an object per command. Error codes and
exit codes are stable; parameter errors with `--json` also follow the contract. The
complete description is under [JSON Contract](reference/json-contract.md) and in
[ADR 0002](adr/0002-json-contract.md).

**Inference and Context Budget.** `LlamaEngine` checks that the file exists and has a
chat template. Metal uses 999 GPU layers, the CPU 0; the thread count follows the
detected core count. The context is `min(8192, n_ctx_train)`; `DEFAULT_CONTEXT` is
8192. If the template contains `enable_thinking`, an empty thinking block is appended; a
leading thinking block in the response is removed. The prompt consists of a system message
and a user message; the user text is inserted between `<text>` and `</text>` and
the instruction is repeated afterward. The parts are tokenized separately so that
control characters in the user text remain ordinary text. With a JSON schema, a
grammar is generated and combined with greedy sampling. Inputs that are too long or
truncated responses are errors. Tasks calculate with 256 tokens reserve for
template and instruction; if fewer than 128 tokens remain for input, the context is too
small. Splitting is lossless at paragraph, line, sentence, and word boundaries, and as a last resort in the
middle, between two characters.

**Languages.** For read texts (`read_text`: `lm-text`, `lm-git issue`, `lm-route
route`), `whatlang` detects German or English from an allowlist; without letters,
German is assumed and a warning is added. `--lang` overrides detection.
`lm-web` sets `meta.language` from `--lang` or detection of the page text, without
fallback. `--lang` exists only for these commands; the other tools reject it with a
usage error and exit code 2. The language of reports, drafts, and translations is
controlled by `--to`. The
prompts are in English and name the desired language.

**Security.** The trust boundaries and protection mechanisms are in
[Security](explanation/security.md). In short: user text is treated as data and
pre-scanned for common prompt-injection patterns (`lm-core::guard`, optional
`--strict-input`), but this is not a guaranteed protection against adversarial input;
`lm-db` is read-only; `lm-web` checks addresses before every connection; `lm-models`
checks names, size, range, and SHA-256; `lm-git` calls programs without a shell;
`lm-vault` reads the vault only through `md-mcp` read-only and verifies quotes verbatim
in `ask`; `lm-audit` scans read-only with bounded traversal skipping symlinks and
binary/oversized files; `lm-log report` and `lm-db report` verify reported numbers
against the prompt input (`lm-core::verify`).

**Diagnostics.** Errors and notices go to stderr without `--json`; see
[JSON Contract](reference/json-contract.md#envelope). `--verbose` shows llama.cpp messages; without
the option they are suppressed. Download progress appears only in the terminal on stderr. `meta` contains
model file, language, and duration. No separate log files are written.

**Model Selection.** Rules and numbers are in [Models](reference/models.md), the
rationale in [Model Selection](explanation/model-selection.md).

## 9. Architecture Decisions

| ADR | Status | Decision |
| :--- | :--- | :--- |
| [ADR 0001](adr/0001-inference-llama-cpp-2.md) | accepted, 2026-12-25 | Inference with `llama-cpp-2`, GGUF, on macOS with `metal`, JSON via grammars; version pinned exactly, only `engine.rs` knows the API |
| [ADR 0002](adr/0002-json-contract.md) | accepted, 2026-12-25 | Unified JSON envelope `lm-tools/v1` for all tools, fixed error codes and exit codes, `data` per command |
| [ADR 0003](adr/0003-vault-search-via-md-mcp.md) | accepted, 2026-12-26 | `lm-vault` starts `md-mcp` as a child process and uses its search via MCP over stdio; own small client, no new dependency |
| [ADR 0004](adr/0004-diagram-gen-standalone-binary.md) | accepted, 2026-12-27 | `diagram-gen` as a standalone crate without `lm-core`; SVGs byte-identical to the Python version, exempt from ADR 0002 |
| [ADR 0005](adr/0005-lm-audit-policy-scanner.md) | accepted, 2026-12-28 | `lm-audit` as a standalone crate with declarative TOML policies, bounded `std::fs` static `scan`, and optional local GGUF `review` |
| [ADR 0006](adr/0006-lm-vault-local-synthesis.md) | accepted, 2026-12-28 | `lm-vault ask` + `models` extending ADR 0003 with on-demand local synthesis via shared `lm-core::tasks::ask` and optional `--fts` without Ollama |

Further decisions follow from code and constraints: no server, shared
crates `lm-core` and `lm-cli`, local files instead of a database service, read-only
SQLite access, deferred PostgreSQL and multi-GPU.

## 10. Quality Requirements and Tests

| Quality Goal | Implementation and Verification |
| :--- | :--- |
| Security | Read-only database access, address protection, checking proxy, download checksums, `lm-core::guard` pre-scan (`--strict-input`), bounded read-only `lm-audit` traversal, `unsafe` forbidden; unit and CLI tests |
| Correctness | JSON contract tests, lossless splitting, verbatim quote checking in `lm-web ask` and `lm-vault ask`, numeric report verification (`lm-core::verify`), model selection tests with replacement generator, deterministic prompt-eval regression suite (`tests/eval.rs`) |
| Traceability | Clear error codes and exit codes, warnings, `meta`, `--verbose`; ADRs and arc42 |
| Maintainability | Small tool crates, `Generator` trait, shared CLI, tests possible without a model |
| Portability | Metal on macOS ARM64, CPU otherwise; platform status see [Known Limitations](../README.md#known-limitations) |

Local checks:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
LM_MODELS_DIR=/path/to/gguf cargo test --release --workspace -- --ignored --test-threads=1
LM_MODELS_DIR=/path/to/gguf cargo test --release -p lm-cli --test eval -- --ignored --nocapture
```

Tests with real models and Chromium are marked with `#[ignore]`. The fourth
command runs them and needs `LM_MODELS_DIR` and Chrome or Chromium. To run only the
model tests, add `--test model` before `--`. The fifth command runs the deterministic
prompt-evaluation and golden-dataset regression suite (`crates/lm-cli/tests/eval.rs`
against `tests/fixtures/eval/`), checking per-category pass-rate thresholds
(`thresholds.json`) across routing, text tasks, grounded QA, numeric report
verification, and prompt-injection resistance; optional `LM_EVAL_MODEL` pins a GGUF
file and `LM_EVAL_OUT=<FILE>` writes a machine-readable JSON report.

## 11. Risks and Technical Debt

- **Platform and project limits.** Linux is untested, GitHub was tested only with a
  `gh` stand-in, PostgreSQL and multi-GPU are deferred, and CI does not
  build/test; details under
  [Known Limitations](../README.md#known-limitations).
- **Only one verified environment.** Statements about runtime rely on one
  verified environment; other hardware, Linux, or other models are not covered.
- **Model-dependent tests skipped by default.** The real model and
  browser tests run only with `--ignored` and a matching environment.
- **Pinned, unstable library.** `llama-cpp-2` 0.1.x does not guarantee a stable API;
  it is pinned exactly and encapsulated only in `engine.rs`.
- **Prompt injection is not solved.** Instructions in third-party texts are treated as data,
  but that is not a secure protection. Do not process output about third-party texts without
  verification; `lm-db ask` can misunderstand the question; `lm-web ask`
  can return a quote that does not match the question.
- **Dependencies of web analysis.** `lm-web --js` needs Chrome or Chromium;
  pages with login or bot protection do not work; long pages need about half a
  minute for `ask`. `--allow-local` deliberately disables address protection.
- **External vault dependencies.** `lm-vault` needs the external server `md-mcp` in
  `PATH` and a vault indexed with `md-indexer`; `retrieve` and default `ask` need
  Ollama for the vectors (`search` and `ask --fts` work without Ollama). Search quality
  depends on the index and the server.
- **Small models.** Quality of summaries, tags, reports, and SQL queries
  depends on the local model; this is cushioned by rules and quotes, not
  guaranteed.

Open questions for the owner: Linux build and test, real `gh` tests, decision on
PostgreSQL and multi-GPU, measurements for runtime and memory requirements.

## 12. Glossary

| Term | Meaning |
| :--- | :--- |
| **GGUF** | File format for local language models that `llama-cpp-2` loads |
| **Quantization** | Compression of model weights, for example `Q4_K_M` or `Q8_0`; smaller usually means faster but less accurate |
| **KV Cache** | Cache for the context; grows with context length and is counted in the memory budget |
| **Metal / CPU** | Compute paths: Metal on macOS ARM64, CPU otherwise |
| **Memory Budget** | Share of RAM that model and KV cache should occupy at most |
| **Context** | Token window of the model; the tools calculate with at most 8192 tokens |
| **Envelope** | The JSON object `lm-tools/v1` with `contract`, `tool`, `status`, `data`, `error`, `warnings`, `meta` |
| **Route / Matrix** | Category of a prompt and assigned agent in `lm-route` |
| **Vault** | Directory of Markdown files indexed with `md-indexer`, searched by `lm-vault` through the `md-mcp` server |
| **Main Content** | The article text of a website detected by Readability; if it is missing, the whole page is used |
| **Verification Proxy** | Local proxy between Chromium and the network that checks every address before the connection |
| **Chat Template** | Template stored in the model for system and user messages; without it, a model is not loaded |
