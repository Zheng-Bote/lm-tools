# Architecture Diagrams

> English | [Deutsch](README_de.md)

Index of the diagrams for [arc42](../arc42.md). The sources are next to the rendered SVGs.

State: 2026-12-28, commit `58faba2`.

## Overview

| No. | Diagram | Focus | arc42 Section | SVG |
| :--- | :--- | :--- | :--- | :--- |
| 00 | `00-system-context` | System boundary, users, local files and policies, Markdown vault, Hugging Face, GitHub, websites, md-mcp, Ollama | [§3 Context and Scope](../arc42.md#3-context-and-scope) | [00-system-context.svg](00-system-context.svg) |
| 00 | C4 System Context | Second representation of 00 as a Structurizr model with legend | [§3 Context and Scope](../arc42.md#3-context-and-scope) | [SystemContext.svg](structurizr/SystemContext.svg), [SystemContext-key.svg](structurizr/SystemContext-key.svg) |
| 01 | `01-crates-and-dependencies` | Eleven `lm-*` crates, shared crates, runtime libraries, and md-mcp (`diagram-gen` stands alone) | [§5 Building Block View](../arc42.md#5-building-block-view) | [01-crates-and-dependencies.svg](01-crates-and-dependencies.svg) |
| 02 | `02-text-task-flow` | Input, injection guard, model selection, chunking, generation, post-checks, JSON envelope, error path | [§6 Runtime View](../arc42.md#6-runtime-view) | [02-text-task-flow.svg](02-text-task-flow.svg) |
| 03 | `03-lm-web-fetch-and-address-protection` | HTTP path and Chromium with checking proxy, extraction, errors | [§6 Runtime View](../arc42.md#6-runtime-view) | [03-lm-web-fetch-and-address-protection.svg](03-lm-web-fetch-and-address-protection.svg) |

The compact overview SVG for the README is at
[docs/diagrams/architecture.svg](../diagrams/architecture.svg) and is maintained separately from
these diagrams.

## Sources

Analyzed files and central symbols:

- `Cargo.toml`, `crates/*/Cargo.toml`
- `crates/lm-core/src/{hardware,catalog,select,engine,chunk,language,guard,verify,contract}.rs`,
  `crates/lm-core/src/tasks/{mod,summarize,classify,extract,ask}.rs`, `models.toml`
- `crates/lm-cli/src/lib.rs` (`Options`, `Cli`, `main`, `read_text`, `InputGuard`,
  `check_input`, `load_engine`, `models`), `crates/lm-cli/tests/eval.rs`
- `crates/lm-text/src/{main.rs,tasks/tag.rs,tasks/translate.rs}`
- `crates/lm-log/src/{main.rs,parse.rs,anomaly.rs,report.rs}`
- `crates/lm-db/src/{main.rs,database.rs,ask.rs}`
- `crates/lm-git/src/{main.rs,repo.rs,draft.rs}`
- `crates/lm-models/src/{main.rs,hub.rs}`
- `crates/lm-route/src/{main.rs,matrix.rs}`, `routes.toml`
- `crates/lm-web/src/{main.rs,address.rs,http.rs,browser.rs,proxy.rs,extract.rs,ask.rs}`
- `crates/lm-vault/src/{main.rs,mcp.rs,vault.rs,chapter.rs,ask.rs}`
- `crates/lm-audit/src/{main.rs,policy.rs,scan.rs,review.rs}`, `policies.toml`
- `crates/diagram-gen/src/{main.rs,parser.rs,date.rs,gantt.rs,swimlane.rs,svg.rs}`
- `docs/adr/0001-inference-llama-cpp-2.md` through `docs/adr/0006-lm-vault-local-synthesis.md`,
  `docs/contract/envelope.v1.schema.json`
- `.github/workflows/security.yml`, `.github/workflows/release-sbom.yml`, `deny.toml`

## Rendering

Prerequisites: `d2` (v0.12.0 was used with `--layout=tala`) and `structurizr`.
All D2 sources and the Structurizr export script are invoked by one script:

```sh
./docs/architecture/render.sh
```

The script renders each `*.d2` with `d2 --layout=tala` to the SVG of the same name and then
calls `structurizr/render.sh`:

```sh
cd docs/architecture/structurizr
structurizr validate -w workspace.dsl
structurizr export -w workspace.dsl -f svg -o .
```

The SVGs are offline and contain no external resources except the SVG namespaces.
