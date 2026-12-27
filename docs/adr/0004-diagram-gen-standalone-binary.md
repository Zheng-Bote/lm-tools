# ADR 0004: diagram-gen as a Standalone Rust Binary

> English | [Deutsch](0004-diagram-gen-standalone-binary_de.md)

Status: accepted, 2026-12-27

## Context

`diagram-gen` creates Gantt and swimlane diagrams as SVG files from JSON or a compact
pipe syntax. Today it is a Python script in the project `agent-kit`. It needs a Python
interpreter and finds its library through `AGENT_KIT_HOME` or fixed directories. It should
become a single file that runs without either.

`lm-tools` already has a Rust workspace, checks, and release archives. However, its shared
crate `lm-cli` depends on `lm-core`, and `lm-core` links `llama-cpp-2`. `diagram-gen`
needs neither a model nor inference.

## Decision

- `diagram-gen` is ported to Rust as the crate `crates/diagram-gen` in this workspace.
- The crate depends on no other crate of the workspace, in particular not on `lm-cli` or
  `lm-core`. It uses only `clap`, `serde_json`, and `tempfile`, which the workspace
  already contains. The few date calculations are written by hand.
- It is a replacement for the Python version: same options, same input formats, same exit
  codes (`0` success, `1` drift with `--check`, `2` error), and same fields with `--json`.
- For the same valid input, the SVG is byte-identical to that of the Python version.
- [ADR 0002](0002-json-contract.md) therefore does not apply to `diagram-gen`. The name
  without the prefix `lm-` marks this exception.
- Messages are in English, as in the other tools. Their wording is not part of the
  compatibility.

## Reasons

- `--check` compares the complete text of the SVG. Any deviation would report existing
  diagrams as outdated.
- Existing calls in skills and scripts keep working without changes.
- Without `lm-core`, the binary stays small, builds quickly, and needs no C++ toolchain.
- No new dependency enters the workspace.

## Rejected Alternatives

- **Bundling Python (PyInstaller, PyOxidizer):** large, and still a Python runtime inside.
- **Using `lm-cli` and the JSON contract:** links `llama-cpp-2` and breaks existing calls
  through different exit codes and output.
- **Separating `lm-cli` from `lm-core`:** changes all tools for the sake of one.
- **Own repository:** a better fit by topic, but needs its own checks and releases.

## Consequences

- On macOS, the binary is a single file that dynamically links only system libraries. A
  fully static binary is possible only on Linux with a `musl` target; it is not part of
  this decision.
- The SVGs still name fonts and do not embed them. Their appearance depends on the viewer.
- Reference SVGs created with the Python version are stored as test data. Number
  formatting, text length in Unicode characters, and month arithmetic need their own tests.
- `agent-kit` keeps its Python version. Where both are installed in the same directory, the
  binary overwrites the script. Changes to the output must be made in both versions.
- After `lm-vault`, this is the second tool in `lm-tools` without a local language model,
  and the first one outside the JSON contract. README, reference, and arc42 must say so.
