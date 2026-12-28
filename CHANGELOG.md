# Changelog

> English | [Deutsch](CHANGELOG_de.md)

All notable changes to `lm-tools`. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

## [Unreleased]

### Added

- `lm-audit`: two-phase local policy and compliance scanner (ADR 0005) with declarative
  TOML rules (`rules`, `scan` without a model, safe `std::fs` traversal) and optional
  local GGUF semantic review (`review`).
- `lm-vault ask` (with optional `--fts` without Ollama) and `lm-vault models` (ADR 0006):
  grounded local synthesis over retrieved vault chapters with verbatim quote verification
  and per-quote `path`/`heading`/`result` attribution, extracted into shared
  `lm-core::tasks::ask` used by both `lm-web` and `lm-vault`.
- `lm-text extract --schema <FILE>` extracts structured JSON matching a local JSON Schema
  file (≤ 64 KiB, no external `$ref`) via grammar-constrained local inference.
- Deterministic number verification for `lm-log report` and `lm-db report`: numbers in
  generated reports are checked against the exact data passed to the model (handling DE/EN
  decimal and thousands formats); unverified numbers emit a warning and are listed under
  `data.unverified_numbers`.
- Heuristic prompt-injection pre-scan (`lm-core::guard`) for model-backed commands that
  process untrusted external text (`lm-text`, `lm-web summarize`/`ask`, `lm-log report`,
  `lm-route route`, `lm-git issue`): emits non-destructive `warnings` by default and
  supports `--strict-input` to reject matching inputs before loading a model (exit code 3).
- `lm-route route --explain` returns `confidence` (`high`, `medium`, `low`) and a short
  English `reason` via grammar-constrained classification (`lm-core::tasks::classify::run_explained`).
- Custom `lm-route` matrices support optional `patterns` regex lists for a deterministic
  fast path without loading a model (`source: "rule"` vs. `"model"`, bypassable via
  `--no-fast-path`).
- Deterministic time-bucket anomaly detection in `lm-log stats` and `lm-log report`
  (`--bucket <SECONDS>`, Modified Z-Score with Z-Score fallback, `data.anomalies`).
- Read-only column profiling in `lm-db info --stats` (and optional `--table <NAME>`)
  reporting `non_null`, `nulls`, `distinct`, and numeric `min`/`max`/`avg` per column
  under the existing authorizer, length, and 30-second timeout limits.
- Deterministic prompt-evaluation and golden-dataset regression suite
  (`crates/lm-cli/tests/eval.rs`, `tests/fixtures/eval/`): non-ignored integrity and
  evaluator tests run in `cargo test --workspace`; the `#[ignore]` local-model runner
  enforces per-category pass-rate thresholds (`thresholds.json`) across routing, text,
  grounded QA, report fact-checking, and prompt-injection decoys and supports
  `LM_EVAL_MODEL`, `LM_EVAL_FILTER`, and `LM_EVAL_OUT`.

## [0.3.0] - 2026-12-27

### Added

- `diagram-gen` creates Gantt and swimlane diagrams offline as SVG files from JSON or a pipe
  syntax. It can take the place of the Python program of the same name from `agent-kit`: the options, exit
  codes, and SVGs are the same, the messages are in English. It needs neither a model nor
  Python and does not follow the JSON contract (ADR 0004).

## [0.2.0] - 2026-12-26

### Added

- `lm-vault` for searching an indexed Markdown vault and loading the chapters of the
  hits: full-text search (`search`) and hybrid search (`retrieve`) via the external
  `md-mcp` server, chapter loading with `--chapters` or `--output`.
- `llms.txt` lists the English documentation pages for AI agents; generated with
  `llms-gen`.

### Changed

- All eight programs now print help, errors, notices, and text output in English
  instead of German. The language of generated reports and summaries is
  still controlled by `--to` (default `de`).
- `--lang` exists only where the input language matters: `lm-text` and `lm-web`
  (except `models`), `lm-git issue`, and `lm-route route`. It now follows the
  subcommand (`lm-text summarize --lang de`).
  Other commands reject it with a usage error and exit code 2; scripts that pass
  `--lang` to them must stop doing so. JSON fields, error codes, and exit codes are
  unchanged.

### Fixed

- The documentation no longer claims that `release-sbom` never ran; it ran
  successfully for v0.1.0.

## [0.1.0] - 2026-12-25

First release.

### Added

- Shared core `lm-core` and the text tool `lm-text`: hardware detection,
  model selection, local inference with `llama-cpp-2` and GGUF models, summarizing,
  translating, tags, and categories.
- Unified JSON contract `lm-tools/v1` with schema and ADR 0002.
- `lm-log` for counting and grouping logs and for reports, `lm-db` for read-only
  SQLite queries, SQL translation, and reports, `lm-git` for diffs, commits, issues,
  pull requests, and branches, `lm-route` for mapping prompts to agents.
- `lm-models` for listing and downloading recommended models from Hugging Face, with
  resume, range checking, and SHA-256 checksum.
- `lm-web` for loading, summarizing, and questioning websites: main content as
  Markdown, HTTP path and Chromium path with local checking proxy.
- Documentation in English (`<name>.md`) and German (`<name>_de.md`).
- `NOTICE` with copyright and origin.
- Prebuilt programs for macOS (Apple Silicon) with license texts, SBOMs, and checksums, built by
  `scripts/release/macos.sh`.
- Security checks in GitHub Actions (Trivy, OSV Scanner, `cargo-audit`,
  `cargo-deny`) and the `release-sbom` workflow for CycloneDX and SPDX SBOMs.

### Changed

- Shared CLI behavior moved to `lm-cli`.
- Installation to `~/.local/bin` documented.
- Project renamed to `lm-tools`.
- Documentation split into tutorial, how-to guides, reference, explanation, arc42, and
  architecture diagrams; README reduced to an overview.

### Fixed

- Findings from reviews fixed, including address protection and redirects in
  `lm-web`, unencrypted pages with `--js`, checksums and resume in
  `lm-models`, read-only protection in `lm-db`, model selection, and grouping in `lm-log`.
- Model paths in the documentation kept neutral.

### Security

- `cargo deny` baseline with license allowlist, pinned GitHub Actions, and
  source restriction to crates.io.
- Protection against local and private targets in `lm-web` via verified name resolution and
  a checking proxy for Chromium; checking download names and checksums in
  `lm-models`.

[Unreleased]: https://github.com/Zheng-Bote/lm-tools/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/Zheng-Bote/lm-tools/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Zheng-Bote/lm-tools/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Zheng-Bote/lm-tools/releases/tag/v0.1.0
