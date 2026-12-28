# ADR 0005: Local Policy and Compliance Scanner `lm-audit`

> English | [Deutsch](0005-lm-audit-policy-scanner_de.md)

Status: proposed, 2026-12-28

## Context

`lm-tools` already checks its own dependencies and repositories in CI with Trivy, OSV
Scanner, `cargo-audit`, and `cargo-deny`. Those tools cover known vulnerabilities,
licenses, and generic secret patterns, but they cannot enforce project- or domain-specific
policies (such as PII/PHI logging rules, internal API constraints, or team conventions)
nor perform offline semantic checks on code or diffs without sending source code to a
cloud provider.

A two-phase local scanner — fast deterministic TOML rules first, optional local GGUF
semantic review second — fits the offline, single-binary model of `lm-tools` and can be
called both directly in the shell and by an external agent runtime.

## Decision

- `lm-audit` is added as a standalone tool crate `crates/lm-audit` in the workspace,
  following the existing crate layering `lm-audit` → `lm-cli` → `lm-core`, with no
  dependency on other tool crates.
- No new third-party dependency is added. `lm-audit` uses only workspace crates (`clap`,
  `lm-cli`, `lm-core`, `regex`, `serde`, `serde_json`, `toml`) and a bounded
  `std::fs::read_dir` directory traversal that skips symlinks and binary files.
- Policies are defined in declarative TOML (`[[rule]]` entries with `id`, `severity`,
  `description`, `patterns`, optional `mitigations`, `reference`, and `hint`), mirroring
  the `routes.toml` pattern of `lm-route`.
- Phase 1 (`lm-audit scan`, `lm-audit rules`) runs strictly deterministically without
  loading a GGUF model. Phase 2 (`lm-audit review`) runs Phase 1 first and then invokes
  the local model behind `lm_core::engine::Generator` with JSON-Schema grammar sampling.
- `lm-audit` operates strictly read-only: it never modifies scanned files and never
  executes scanned code.
- [ADR 0002](0002-json-contract.md) applies without modification: finding policy
  violations is a normal successful scan result (`status: "ok"`, exit code `0`). Machine
  callers evaluate `data.summary` (counts by severity) or filter output with
  `--min-severity`.

## Reasons

- Separating `lm-audit` from `lm-git` keeps `lm-git` focused on Git/GitHub workflows and
  allows auditing arbitrary files, directories, or piped text outside a Git repository.
- Keeping [ADR 0002](0002-json-contract.md) exit codes unchanged preserves contract
  uniformity across all `lm-*` tools; scriptable gates remain trivial via `jq` on
  `data.summary`.
- Avoiding a `.gitignore` walker crate keeps the dependency footprint and `cargo-deny`
  surface unchanged in v1.
- Running Phase 2 locally guarantees that sensitive source code never leaves the machine.

## Rejected Alternatives

- **Subcommand `lm-git audit`:** ties policy scanning to Git repositories and widens
  `lm-git` beyond VCS operations.
- **Non-zero exit code for `--fail-on` findings:** diverges from the fixed error/exit code
  mapping in [ADR 0002](0002-json-contract.md) where non-zero codes mean tool failures.
- **Adding the `ignore` crate for directory walking:** introduces a new dependency tree
  for v1 when bounded `std::fs` traversal is sufficient.
- **Using OPA/Rego or AST parsers (`tree-sitter`, `syn`):** adds heavy runtime or
  grammar dependencies outside the scope of a lightweight CLI tool.

## Consequences

- The workspace grows to ten tools; `README.md`, `README_de.md`, `docs/arc42.md`,
  `docs/arc42_de.md`, architecture diagrams, and `scripts/release/macos.sh` must be
  updated when `lm-audit` is implemented.
- Without `.gitignore` parsing, directory scans rely on explicit paths, binary/size
  limits, and skipping common build directories (such as `.git` and `target`) unless
  targeted explicitly.
- Phase 2 semantic findings depend on the quality of the local GGUF model and must be
  clearly separated from deterministic Phase 1 findings in both plain text and JSON.
