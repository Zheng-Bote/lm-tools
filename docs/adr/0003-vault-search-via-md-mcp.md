# ADR 0003: Vault Search via the MCP Server md-mcp

> English | [Deutsch](0003-vault-search-via-md-mcp_de.md)

Status: accepted, 2026-12-26

## Context

`lm-vault` should search Markdown vaults and output the chapters of the hits. The index,
the full-text search, and the hybrid search already exist in the project
[md_indexer-searcher](https://github.com/Zheng-Bote/md_indexer-searcher). Its server
`md-mcp` offers them over the Model Context Protocol (MCP). This is the first time a tool
depends on the interface of another project.

## Decision

- `lm-vault` starts `md-mcp` as a child process for each call, with an argument list and
  without a shell, and talks to it in JSON-RPC 2.0 over stdio.
- Only `vault_search`, `vault_retrieve`, and `vault_document` are used.
- The MCP client is written by hand and lives only in `lm-vault/src/mcp.rs`.
- `lm-vault` itself determines the chapter of a hit from the heading and the text snippet.

## Reasons

- Search and ranking stay in one place; `lm-vault` does not know the schema of the index
  database.
- `md-mcp` opens the index read-only and removes detected secrets from the texts.
- Over stdio, no running service and no open port are needed.
- The client needs only the handshake and the tool call. That does not justify another
  dependency.
- `vault_search` names no chapter, and headings occur several times in books. The name
  alone is therefore not enough.

## Rejected Alternatives

- **Reading the index database directly:** ties `lm-vault` to an internal schema and
  bypasses the removal of secrets.
- **REST API `md-api`:** needs a running service.
- **MCP library:** another dependency for two methods.

## Consequences

- `md-mcp` must be installed and the vault indexed with `md-indexer`; `retrieve` also
  needs Ollama.
- The client announces protocol version `2025-06-18` but does not check the version in the
  server's answer. If tools or fields change, the call ends with `external` or returns
  incomplete hits; `lm-vault` must then be adapted.
- The tests run against a fake server. They do not notice changes in the real `md-mcp`.
- Every call starts the server anew. Loading the vectors for `retrieve` can take several
  seconds for large vaults.
