# Process Text

> English | [Deutsch](process-text_de.md)

This guide shows how to use `lm-text` to summarize, translate,
tag, categorize, and extract structured data from texts. The options are under
[Commands](../reference/commands.md#lm-text).

## Summarize

`lm-text summarize` summarizes a text in its language in three to five sentences:

```sh
lm-text summarize bericht.txt
cat bericht.txt | lm-text summarize
lm-text summarize bericht.txt --lang de
```

Without a file, the command reads `stdin`. Long texts are split and condensed in several
rounds so that the model's context is sufficient.

## Translate

`lm-text translate` translates between German and English. Without `--to`, it translates into
the respective other language:

```sh
lm-text translate brief.md
lm-text translate brief.md --to en
lm-text translate brief.md --lang de --to en
```

If the text is already in the target language, the command aborts with an input error.
In that case, specify `--lang` for the source language. Whitespace between the chunks is
preserved.

## Assign Tags

`lm-text tag` assigns at most `--max` tags (default 5, allowed 1 to 5):

```sh
lm-text tag artikel.txt
lm-text tag artikel.txt --max 3
cat artikel.txt | lm-text tag --max 3
```

The command removes leading hash signs, empty tags, and duplicate tags.

## Categorize

`lm-text categorize` assigns the text to exactly one given category. The
categories are comma-separated and must include at least two different ones:

```sh
lm-text categorize mail.txt --categories Rechnung,Termin,Werbung
lm-text categorize mail.txt --categories Rechnung,Termin,Werbung --lang de
```

## Extract Structured Data

`lm-text extract` extracts fields matching a JSON schema file (at most 64 KiB, JSON
object without external `$ref` links). Without `--json`, it prints formatted JSON; with
`--json`, the value is under `data.extracted`:

```sh
lm-text extract invoice.txt --schema /path/to/schema.json
cat invoice.txt | lm-text extract --schema /path/to/schema.json --json
```

Texts longer than the remaining model context fail with a generation error instead of
being truncated silently.

## Route a Prompt to an Agent

`lm-route` assigns a prompt to a category from a matrix and thus to an agent.
It only recommends and executes nothing:

```sh
echo "Schreib ein Backup-Skript" | lm-route route
lm-route route --matrix /path/to/routes.toml
lm-route matrix
```

The built-in matrix and the format of custom matrix files are under
[lm-route](../reference/commands.md#lm-route).

## Output in Scripts

With `--json`, all commands return the same envelope; examples with `jq` are under
[Use in Scripts](use-in-scripts.md). The output formats are in the
[JSON Contract](../reference/json-contract.md).
