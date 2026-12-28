# Search the Vault

> English | [Deutsch](search-vault_de.md)

This guide shows how to use `lm-vault` to search a Markdown vault and load the
chapters of the hits. The options are under
[Commands](../reference/commands.md#lm-vault), the machine-readable output under
[JSON Contract](../reference/json-contract.md).

## Prerequisites

`lm-vault search` and `lm-vault retrieve` need no GGUF model. `lm-vault ask` loads a
local GGUF model on demand to synthesize a grounded answer from the loaded chapters
(`lm-vault models` lists available models). `lm-vault` reads the vault only through
the external server `md-mcp` from
[md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher): the server
must be in `PATH`, and the vault must be indexed with `md-indexer`. The server opens
the index read-only. `search` and `ask --fts` work without Ollama; `retrieve` and the
default `ask` need Ollama for the vectors.

Point `lm-vault` at the vault once, via the environment or per call:

```sh
export LM_VAULT=/path/to/vault
lm-vault search template
```

Without `--vault` and without `LM_VAULT`, the current directory is used. `--db` uses
a single index file instead of the vault's. The server program can be changed with
`--server` (environment `LM_MD_MCP`); the default is `md-mcp`.

## Search: Full Text

`search` is the fast full-text search in the FTS5 syntax. Put terms with special
characters in quotes, or the server reports a syntax error:

```sh
lm-vault search '"C++" AND template'
lm-vault search kafka --limit 10
```

`--limit` (1 to 100, default 20) bounds the hits; the full-text search itself returns
at most 20 hits, so a higher limit does not add more. It names documents only, not
chapters. Without `--chapters` or `--output`, the output is a numbered list with
document name, path, and snippet; if nothing matches: `No hits`.

## Retrieve: Hybrid Search

`retrieve` combines full text, vectors, and the knowledge graph and needs Ollama. It
names the chapters of the hits, not only the documents:

```sh
lm-vault retrieve 'How is the proxy configured?'
lm-vault retrieve proxy --scope-path docs/ --scope-tag howto
```

`--scope-path` and `--scope-tag` narrow the search and can be given multiple times;
`--mode <ID>` selects an answer mode from the prompt collection of `md-indexer`.

## Load Chapters

`--chapters` prints the chapters of the hits to stdout in hit order; `--output`
saves them in a Markdown file and loads them even without `--chapters`:

```sh
lm-vault search template --chapters
lm-vault retrieve proxy --output /path/to/out/proxy-kapitel.md
lm-vault search template --output /path/to/out/result.md --force
```

A chapter starts at a heading and contains its subsections. For
`search`, the text snippet of the hit determines the chapter. `retrieve` names the
heading; when several headings share a name, such as "Summary" in a book, the snippet
decides. The output begins with `# Search results: …`
and introduces each chapter with its hit number and source. If no hit
yields a chapter: `No chapters found`.

Loading follows rules, and each effect is a notice:

- A chapter longer than `--max-chars` (default 100000) is loaded without its
  subsections; if it then has no further heading and is still longer, it is loaded
  fully. In documents with few headings, a chapter can therefore be the whole book.
- A chapter already contained in an earlier chapter is not repeated.
- A hit without an assignable chapter is skipped.

Without `--json`, notices appear on stderr as `note: …`; with `--json` they
are in the `warnings` field.

## Ask the Vault

`ask` loads the chapters of the top hits (default `--limit 5`) and lets a local GGUF
model answer the question strictly from those chapters, with word-for-word quotes
mapped back to their source document and heading:

```sh
lm-vault ask 'How is the proxy configured?'
lm-vault ask 'proxy timeout' --fts --to en
lm-vault ask 'Which TLS version is required?' --scope-path docs/ --json
```

Use `--fts` when Ollama is unavailable (`--fts` cannot be combined with
`--scope-path`, `--scope-tag`, or `--mode`). If the vault returns no hits or no
chapters, `ask` answers immediately without loading a GGUF model.

## Save Rules

The output file must end in `.md` and its directory must exist; `lm-vault` does not
create directories. An existing file is overwritten only with `--force`. The file is
written via a neighbor file `.lm-vault-*.part` first, so that no half-written file is
left behind. If loading yields no chapter, nothing is written and a notice says so.
Avoid the vault itself as the output directory: `md-indexer` would index the file on
its next run.

## In Scripts

With `--json`, `data` contains `query`, `results`, `chapters` (`null` unless chapters
are loaded), and `output` (`null` unless chapters are saved). An empty query ends with
`usage` (exit code 2); a server that does not start, does not answer, or fails ends
with `external` (exit code 6). `--timeout` (default 300 seconds) bounds each answer
of the server.