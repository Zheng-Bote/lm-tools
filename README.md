# lm-tools

> English | [Deutsch](README_de.md)

CLI tools in Rust that work with local language models. Primarily for macOS
(Apple Silicon, Metal), secondarily for Linux (CPU). German and English. The tools
share the `lm-cli` and `lm-core` crates; only `diagram-gen` stands alone and needs no
model. The architecture is in [docs/arc42.md](docs/arc42.md).

> [!TIP]
> use the lm-tools with [ZeroClaw](https://github.com/zeroclaw-labs/zeroclaw).\
> ZeroClaw is an agent runtime — a single Rust binary you configure and run. It talks to LLM providers (Anthropic, OpenAI, Ollama, and ~20 others), reaches the world through 30+ channels (Discord, Telegram, Matrix, email, voice, webhooks, your own CLI), and acts through tools (shell, browser, HTTP, hardware, custom MCP servers). Everything runs on your machine, with your keys, in your workspace.

## Architecture

![Architecture](docs/diagrams/architecture.svg)

Overview of the tools, the shared crates, local data, and external
services. More diagrams and sources: [docs/architecture/README.md](docs/architecture/README.md).

## Prerequisites

- Rust, CMake, a C++ compiler, and libclang (macOS: Xcode Command Line Tools); on
  Linux also OpenMP (`libgomp`).
- A directory with GGUF models; `lm-models` can fill it. For `lm-web --js`,
  Chrome or Chromium is required; for GitHub operations, `git` and `gh`.
- For `lm-vault`: the `md-mcp` server from
  [md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher) in `PATH`
  and a vault indexed with `md-indexer`; `retrieve` and default `ask` additionally need
  Ollama for the vectors (`search` and `ask --fts` work without Ollama). `search` and
  `retrieve` need no GGUF model; `ask` loads a local GGUF model on demand.

## Installation

### Prebuilt programs for macOS

For Apple Silicon with macOS 14 or later, the release contains the finished programs:

```sh
curl -LO https://github.com/Zheng-Bote/lm-tools/releases/download/v0.3.0/lm-tools-v0.3.0-macos-arm64.tar.gz
tar xzf lm-tools-v0.3.0-macos-arm64.tar.gz
mkdir -p ~/.local/bin
cp lm-tools-v0.3.0-macos-arm64/bin/* ~/.local/bin/
```

The programs are not signed with an Apple certificate. If you download the archive with a
browser, macOS blocks them; `xattr -d com.apple.quarantine ~/.local/bin/{lm-*,diagram-gen}` removes
the block.
Checksums and SBOMs are attached to the [release](https://github.com/Zheng-Bote/lm-tools/releases).

### From source

```sh
for tool in lm-text lm-log lm-db lm-git lm-models lm-route lm-web lm-vault lm-audit diagram-gen; do
  cargo install --locked --root ~/.local --path crates/$tool
done
```

The programs are then in `~/.local/bin`; this folder must be in `PATH`. Without
`--root ~/.local`, they end up in `~/.cargo/bin`. To update, run the same command
again; to remove, use `cargo uninstall --root ~/.local lm-text`.

`agent-kit` installs a Python program that is also called `diagram-gen`. Both create the same
SVGs, and the one installed last is used. Copying from the archive overwrites the Python
program; `cargo install` needs `--force` for that. `./install.sh --apply` in `agent-kit` puts
the Python program back.

## Quick Start

```sh
mkdir -p /path/to/gguf
export LM_MODELS_DIR=/path/to/gguf
lm-models download Qwen3-8B --quant Q4_K_M
lm-text summarize bericht.txt
```

Models are downloaded from Hugging Face only on explicit command. The model
directory must exist. A complete walkthrough is in the
[tutorial](docs/tutorials/getting-started.md); the commands and options are in the
[command reference](docs/reference/commands.md).

## Tools

| Tool | Purpose |
| :--- | :--- |
| `lm-text` | Summarize, translate, tag, categorize, and extract schema-conforming JSON from texts |
| `lm-log` | Count, group, detect time-bucket anomalies, and generate fact-checked log reports |
| `lm-db` | Inspect SQLite databases read-only (with optional column stats), query them in SQL or plain language, describe results |
| `lm-git` | Describe changes, draft commits, issues, and pull requests, manage branches and remote |
| `lm-models` | List recommended models and download them from Hugging Face |
| `lm-route` | Map prompts to an agent based on a matrix (optional regex fast path and `--explain`); recommends only |
| `lm-web` | Load websites as Markdown, summarize them, and ask them questions |
| `lm-vault` | Search an indexed Markdown vault via `md-mcp`, load hit chapters, and synthesize cited answers (`ask`) |
| `lm-audit` | Scan files or code against local TOML policies and run optional local semantic reviews |
| `diagram-gen` | Create Gantt and swimlane diagrams offline as SVG files; no model, no JSON contract |

Guides: [How-to Guides](docs/README.md#how-to-guides). Except for `diagram-gen`, output with
`--json` and the `data` fields per command are in the
[JSON Contract](docs/reference/json-contract.md).

## Known Limitations

- Verified only on Apple Silicon (M5 Max, 64 GB, macOS 27) with Qwen3-8B Q4_K_M. Linux has
  never been built or tested.
- `lm-git` with GitHub was tested only against a stand-in for `gh`.
- PostgreSQL for `lm-db` and multi-GPU are deferred.
- The GitHub Actions check security and licenses; they do not build or test the
  project.
- Behavior and limits of `lm-db`, `lm-git`, `lm-vault`, `lm-web`, and `lm-route`, and how they
  handle instructions in third-party texts, are described in
  [Security](docs/explanation/security.md) and in the How-to Guides.

## Links

- [Documentation: Entry Point and Navigation](docs/README.md)
- [Tutorial: Getting Started](docs/tutorials/getting-started.md)
- [Commands](docs/reference/commands.md), [Models](docs/reference/models.md),
  [JSON Contract](docs/reference/json-contract.md)
- [Model Selection](docs/explanation/model-selection.md),
  [Security](docs/explanation/security.md)
- [arc42](docs/arc42.md), [Architecture Diagrams](docs/architecture/README.md)
- [ADR 0001: Inference with llama-cpp-2](docs/adr/0001-inference-llama-cpp-2.md),
  [ADR 0002: JSON Contract](docs/adr/0002-json-contract.md),
  [ADR 0003: Vault Search via md-mcp](docs/adr/0003-vault-search-via-md-mcp.md),
  [ADR 0004: diagram-gen as a Standalone Binary](docs/adr/0004-diagram-gen-standalone-binary.md),
  [ADR 0005: Local Policy Scanner lm-audit](docs/adr/0005-lm-audit-policy-scanner.md),
  [ADR 0006: Local Synthesis in lm-vault](docs/adr/0006-lm-vault-local-synthesis.md)
- [JSON Schema](docs/contract/envelope.v1.schema.json),
  [Changes](CHANGELOG.md)

## License

Apache-2.0, see [LICENSE](LICENSE) and [NOTICE](NOTICE).
