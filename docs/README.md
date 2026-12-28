# lm-tools Documentation

> English | [Deutsch](README_de.md)

`lm-tools` are ten command-line tools in Rust; nine `lm-*` tools work with local GGUF
models (plus model-free commands such as `lm-audit scan` and `lm-vault search`/`retrieve`),
and `diagram-gen` stands alone to draw Gantt and swimlane diagrams. The overview,
prerequisites, installation, and known limitations are in the
[README](../README.md). Every page is available in English
(`<name>.md`) and German (`<name>_de.md`); all diagrams are labeled in English.

## Tutorials

| Page | Content |
| :--- | :--- |
| [Getting Started](tutorials/getting-started.md) | Installation, downloading a model, first summary |

## How-to Guides

| Page | Content |
| :--- | :--- |
| [Manage Models](how-to/manage-models.md) | Catalog, downloads, custom directory, `--model` |
| [Process Text](how-to/process-text.md) | Summarize, translate, tag, categorize, extract JSON, route |
| [Analyze Logs and Databases](how-to/analyze-logs-and-databases.md) | `lm-log` (stats, anomalies, report) and `lm-db` (info/stats, query, ask, report) |
| [Analyze Web Pages](how-to/analyze-web-pages.md) | `lm-web` with HTTP and Chromium |
| [Search the Vault](how-to/search-vault.md) | `lm-vault` with `md-mcp`: full text, hybrid, chapters, local `ask` |
| [Git and GitHub](how-to/git-and-github.md) | `lm-git` for diffs, commits, issues, PRs, and branches |
| [Use in Scripts](how-to/use-in-scripts.md) | JSON, exit codes, and `jq` |

## Reference

| Page | Content |
| :--- | :--- |
| [Commands](reference/commands.md) | All tools, subcommands, and options |
| [JSON Contract](reference/json-contract.md) | Envelope, error codes, exit codes, `data` per command |
| [Models](reference/models.md) | Catalog, hardware budget, selection rules, quantization |
| [JSON Schema](contract/envelope.v1.schema.json) | Machine-readable schema of the envelope |

## Explanation

| Page | Content |
| :--- | :--- |
| [Model Selection](explanation/model-selection.md) | Memory budget, ranking, quantization |
| [Security](explanation/security.md) | Trust boundaries, instructions in text, `lm-db`, `lm-web`, downloads |

## Architecture and Decisions

| Page | Content |
| :--- | :--- |
| [arc42](arc42.md) | Architecture in twelve sections, with embedded diagrams |
| [Architecture Diagrams](architecture/README.md) | Index of the D2 and C4 diagrams, sources, rendering |
| [ADR 0001](adr/0001-inference-llama-cpp-2.md) | Inference with llama-cpp-2 |
| [ADR 0002](adr/0002-json-contract.md) | Unified JSON contract |
| [ADR 0003](adr/0003-vault-search-via-md-mcp.md) | Vault search via md-mcp |
| [ADR 0004](adr/0004-diagram-gen-standalone-binary.md) | diagram-gen as a standalone binary |
| [ADR 0005](adr/0005-lm-audit-policy-scanner.md) | Local policy scanner `lm-audit` |
| [ADR 0006](adr/0006-lm-vault-local-synthesis.md) | Local synthesis in `lm-vault` |
| [Changes](../CHANGELOG.md) | All notable changes per version |

## Project Status

Platform, test, and project limits are under
[Known Limitations](../README.md#known-limitations).
