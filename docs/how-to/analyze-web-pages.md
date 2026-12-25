# Analyze Web Pages

English | [Deutsch](analyze-web-pages_de.md)

This guide shows how to use `lm-web` to load websites as Markdown, summarize them,
and ask them questions. The options are under [Commands](../reference/commands.md#lm-web), the
protection mechanisms under [lm-web Address Protection](../explanation/security.md#lm-web-address-protection).

## Load a Page as Markdown

`lm-web fetch` does not need a model. It loads the main content and outputs it as Markdown;
in text output, if a title is detected, a `# Title` is placed in front:

```sh
lm-web fetch https://example.com/artikel
lm-web fetch https://example.com/artikel --json
```

If extraction does not detect an article, the whole page including menus is used and a
notice is output. Only `http://` and `https://` are allowed. Pages with login or
bot protection do not work.

## Load Pages with JavaScript

If a page needs JavaScript, load it with Chromium via `--js`. Chrome or Chromium
must be installed:

```sh
lm-web fetch https://example.com/app --js
lm-web summarize https://example.com/app --js --to de
```

The Chromium path uses a temporary profile and, without `--allow-local`, a checking proxy that
also checks scripts,
images, and redirects. Chromium is terminated after the call.

## Local or Private Addresses

Local and private addresses are blocked without `--allow-local`, including on redirects
and for everything a page loads afterward with `--js`. Therefore, `lm-web` uses proxies from
the environment only with `--allow-local`:

```sh
lm-web fetch http://127.0.0.1:8000/ --allow-local
lm-web fetch http://127.0.0.1:8000/ --js --allow-local
```

`--allow-local` disables address protection; use it only for trusted
addresses.

## Summarize a Page

`lm-web summarize` summarizes the extracted page text with the local model:

```sh
lm-web summarize https://example.com/artikel
lm-web summarize https://example.com/artikel --to de
lm-web summarize https://example.com/artikel --to en
```

The language of the summary is controlled by `--to` (default `de`).

## Ask a Question About the Page

`lm-web ask` answers a question only from the content of the page. The answer must
cite passages that appear verbatim on the page; the passages are
also output:

```sh
lm-web ask https://example.com/preise "Was kostet das?"
lm-web ask https://example.com/preise "Was kostet das?" --to en
```

If the page contains nothing about it, the text output is „Die Seite enthält dazu nichts.“ (the page contains nothing about that)
and `answer` in JSON is `null`. Answers without a verbatim quote are
discarded; if the model invented one, a warning appears. A real quote can also miss the question;
check the output passages. For long pages, `ask` takes about half a minute.

See also [Security](../explanation/security.md) and
[JSON Contract](../reference/json-contract.md).
