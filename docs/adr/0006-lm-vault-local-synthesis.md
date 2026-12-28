# ADR 0006: Local Grounded Synthesis in `lm-vault` (`ask` and `models`)

> English | [Deutsch](0006-lm-vault-local-synthesis_de.md)

Status: accepted, 2026-12-28

Extends: [ADR 0003](0003-vault-search-via-md-mcp.md)

## Context

Under [ADR 0003](0003-vault-search-via-md-mcp.md), `lm-vault` searches an indexed
Markdown vault through `md-mcp` (`vault_search`, `vault_retrieve`, `vault_document`) and
loads matching chapters without invoking a local language model. Users who want an answer
synthesized from those chapters currently have to read them manually or pass them to
another tool.

At the same time, `lm-web ask` already implements local grounded question answering over
untrusted text with deterministic verbatim-quote verification, and `lm-vault` already
depends on `lm-cli` (which links `lm-core`). Adding a grounded `ask` command directly to
`lm-vault` provides end-to-end offline vault Q&A with verified citations while keeping
`md-mcp` strictly read-only.

## Decision

- `lm-vault` is extended with the subcommands `ask` and `models` and adds a direct
  dependency on `lm-core` (remaining within the layering `lm-vault` → `lm-cli` →
  `lm-core`, with no dependency on `lm-web`).
- The verbatim-quote verification and chunked grounded-QA logic from `lm-web/src/ask.rs`
  is extracted into a shared task module in `lm-core` (`lm_core::tasks::ask`) used by
  both `lm-web` and `lm-vault`.
- `lm-vault ask <QUESTION>` retrieves hits via `md-mcp` (`vault_retrieve` by default, or
  `vault_search` when `--fts` is passed without Ollama), loads their chapters using the
  existing chapter logic, and synthesizes an answer with the local GGUF model only if at
  least one chapter was loaded.
- Every answer must cite verbatim quotes verified against the loaded chapters; each
  verified quote carries its source `path`, `heading`, and hit index. If no chapter
  supports the question, `ask` reports `found: false` instead of answering from model
  memory.
- `lm-vault search` and `lm-vault retrieve` remain strictly model-free and never require
  `LM_MODELS_DIR` or a GGUF file.
- `vault_ask` on `md-mcp` remains unused; all synthesis runs locally through `lm-core`.

## Reasons

- Extracting grounded QA to `lm-core` avoids duplicating quote verification between
  `lm-web` and `lm-vault` and preserves tool crate independence.
- Keeping `search` and `retrieve` model-free preserves zero-overhead vault search.
- Adding `--fts` lets users run `lm-vault ask` even when Ollama is not running.
- Because `lm-vault` already depends on `lm-cli` → `lm-core`, adding `ask` adds no new
  third-party dependency and does not introduce `llama-cpp-2` where it was not already
  linked.

## Rejected Alternatives

- **Keeping `lm-vault` model-free and piping into a new `lm-text ask`:** loses structured
  per-chapter source metadata (`path`, `heading`, hit order) unless a custom intermediate
  format is invented.
- **Delegating to `md-mcp`'s `vault_ask`:** bypasses `lm-tools`'s local GGUF selection,
  JSON grammar constraints, and deterministic verbatim-quote verification.

## Consequences

- Once accepted and implemented, `lm-vault` joins the model-capable `lm-*` tools for
  `ask` and `models`; `README.md`, `README_de.md`, `docs/arc42.md`, `docs/arc42_de.md`,
  `docs/reference/commands*.md`, `docs/reference/json-contract*.md`, and
  `docs/how-to/search-vault*.md` must be updated accordingly.
- `lm-vault ask` without `--fts` requires both Ollama (for `md-mcp` vector retrieval) and
  a local GGUF model (for synthesis), which increases peak memory usage on machines with
  limited RAM; `--fts` mitigates this by avoiding Ollama.
- The core constraints of [ADR 0003](0003-vault-search-via-md-mcp.md) (stdio child
  process without shell, read-only index, hand-written MCP client, own chapter matching)
  remain unchanged.
