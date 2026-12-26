# Use in Scripts

> English | [Deutsch](use-in-scripts_de.md)

All tools return the same envelope to stdout with `--json`, even on errors.
This envelope, all `data` fields, and the error codes are in the
[JSON Contract](../reference/json-contract.md). This guide shows how to use them in
shell scripts with `jq`.

## Extract a Single Field

```sh
lm-text summarize --json bericht.txt | jq -r '.data.summary'
lm-web fetch --json https://example.com/artikel | jq -r '.data.markdown'
lm-log stats --json app.log | jq '.data.groups_total'
lm-db query --json shop.db "SELECT name FROM kunden" | jq -r '.data.rows[][0]'
```

`jq -r` outputs strings without quotes. Unknown fields in `data` are
compatible; the contract changes only on incompatible changes. `--help` and
`--version` are always plain text and do not follow the JSON envelope.

## Evaluate Errors and Exit Codes

The exit codes apply with and without `--json`: `internal` 1, `usage` 2, `input` 3,
`model` 4, `generation` 5, `external` 6 (table:
[Error Codes and Exit Codes](../reference/json-contract.md#error-codes-and-exit-codes)).
With `--json`, an error has `status: "error"`, `data: null`, and an object in
`error` with `code` and `message`.

```sh
lm-text summarize --json /gibt/es/nicht
```

This returns `error.code` = `"input"` and exit code 3. A script can check the exit code
or evaluate the status with `jq`:

```sh
lm-text summarize --json bericht.txt | jq -e '.status == "ok"'
lm-log stats --json app.log | jq -r '.warnings[]'
```

With invalid parameters and `--json`, `command` is `null`, `error.code` is `usage`, and
the exit code is 2. With `--json`, notices are only in the `warnings` field.

## Warnings and Metadata

```sh
lm-models list --json | jq '.data.hardware'
lm-web fetch --json https://example.com/artikel | jq '.meta'
```

`meta` contains the model file name used (or `null`), the detected language, and
the duration in milliseconds. A closed pipe such as `| head` is not an error.

See also [Commands](../reference/commands.md) and
[Process Text](process-text.md).
