# Analyze Logs and Databases

> English | [Deutsch](analyze-logs-and-databases_de.md)

This guide shows how to analyze log files with `lm-log` and SQLite databases with `lm-db`.
The options are under [Commands](../reference/commands.md#lm-log) and
[Commands](../reference/commands.md#lm-db).

## Count and Group Logs

`lm-log stats` does not need a model. It counts lines and entries, detects severity levels, and
groups similar messages (timestamps, numbers, IDs, IPs, and hex values are treated
as placeholders):

```sh
lm-log stats app.log
lm-log stats app.log --top 5
cat app.log | lm-log stats
```

Invalid UTF-8 characters are replaced and reported as a warning. If the file contains no
log entries, the command ends with an input error.

## Generate a Log Report

`lm-log report` takes the evaluation and has the model write a report. It
considers warnings and more severe items first; if there are none, all groups. If only
part of the groups fits into the context, a warning appears; if none fit, an error:

```sh
lm-log report app.log
lm-log report app.log --to en
lm-log report app.log --top 5
```

The text contains the report and below it the evaluation. The
numbers in the evaluation are reliable; the report above them is a model response and is not verified.

## Inspect and Query a Database

`lm-db info` and `lm-db query` do not need a model. `lm-db` opens read-only and allows
only `SELECT`; details are under [lm-db Read-Only](../explanation/security.md#lm-db-read-only):

```sh
lm-db info shop.db
lm-db query shop.db "SELECT * FROM kunden"
lm-db query shop.db "SELECT * FROM kunden" --limit 20
```

`info` shows type, library version, size, encoding, journal mode, `user_version`,
tables with rows and columns, and views and indexes. `query` returns columns and
rows; if there are more rows than `--limit` (default 100), a notice appears in the
warnings. BLOBs appear as placeholder `<BLOB, N Bytes>`.

## Ask in Plain Language

`lm-db ask` translates a question into SQL and executes it. The generated SQL is always in
the output; it can misunderstand the question:

```sh
lm-db ask shop.db "Wie viele Kunden wohnen in Berlin?" --dry-run
lm-db ask shop.db "Wie viele Kunden wohnen in Berlin?"
```

With `--dry-run`, only the SQL is shown. If the SQL is faulty, the command attempts
one correction with the error message. On timeout or read errors, it aborts
immediately. SQLite is supported; for PostgreSQL, see
[Known Limitations](../../README.md#known-limitations).

## Describe a Query Result

`lm-db report` executes a `SELECT` query and has the result described. If only
part of the rows fits into the context, a warning appears; if none fit, an error:

```sh
lm-db report shop.db "SELECT ort, count(*) FROM kunden GROUP BY ort"
lm-db report shop.db "SELECT * FROM kunden" --to en --limit 50
```

See also [JSON Contract](../reference/json-contract.md) and
[Use in Scripts](use-in-scripts.md).
