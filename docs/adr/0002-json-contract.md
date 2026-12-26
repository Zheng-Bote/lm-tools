# ADR 0002: Unified JSON Contract

> English | [Deutsch](0002-json-contract_de.md)

Status: accepted, 2026-12-25

## Context

Scripts and agents should be able to evaluate the output of all tools in the same way.

## Decision

Every call with `--json` writes exactly one JSON object to stdout, even on
errors and invalid parameters. The envelope is defined in `lm-core::contract` and as a
schema in [`envelope.v1.schema.json`](../contract/envelope.v1.schema.json).

- Exception: `--help` and `--version` always print plain text.
- All fields are always present, anything not applicable is `null`.
- `data` contains the result and is an object for every command, never a bare value.
- `error.code` is machine-readable and stable, `error.message` is for humans.
- `contract` increases only on incompatible changes. New fields in `data` are
  compatible, users must ignore unknown fields there.

| `error.code` | Exit code | Meaning |
|---|---|---|
| `internal` | 1 | unexpected error |
| `usage` | 2 | invalid parameters |
| `input` | 3 | input is missing, empty, or unreadable |
| `model` | 4 | no matching model, or it cannot be loaded |
| `generation` | 5 | error during text generation |
| `external` | 6 | a program (`git`, `gh`) or a network service failed |

The exit codes also apply without `--json`.

## Consequences

New tools do not define an outer format of their own, only their `data`.
