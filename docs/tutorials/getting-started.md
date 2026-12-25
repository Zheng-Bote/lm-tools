# Getting Started

English | [Deutsch](getting-started_de.md)

In this tutorial, you install the tools, download a model, and summarize a text.
The flow is designed for Apple Silicon with Qwen3-8B Q4_K_M; the verified
environment and known limitations are under
[Known Limitations](../../README.md#known-limitations).

## 1. Install the Tools

Install the seven tools as described in the [README under Installation](../../README.md#installation).
Afterward, they are in `~/.local/bin`; this folder must be in `PATH`.
Check the installation:

```sh
lm-text --version
```

## 2. Create the Model Directory

The tools need a directory for GGUF files. Create it and set the
environment variable:

```sh
mkdir -p /path/to/gguf
export LM_MODELS_DIR=/path/to/gguf
lm-models list
```

`lm-models list` shows the catalog and, for this hardware, the column „empfohlen“ (recommended),
„geeignet“ (suitable), or „nicht empfohlen“ (not recommended). The column for existing files
still shows `-` everywhere.

## 3. Download a Model

Download Qwen3-8B with the `Q4_K_M` quantization. With `--dry-run`, you first see which
file would be downloaded:

```sh
lm-models download Qwen3-8B --quant Q4_K_M --dry-run
lm-models download Qwen3-8B --quant Q4_K_M
```

The second call downloads the file from Hugging Face, verifies the checksum, and reports
„geladen und geprüft“ (downloaded and verified). An interrupted download is resumed on the next call.
The folder `/path/to/gguf` must already exist; `lm-models` does not create it.

## 4. Check the Selection

Check whether `lm-models` finds the file and which model the tools would choose:

```sh
lm-models list
lm-text models
```

`lm-models list` now shows the path of the file. `lm-text models` shows hardware, budget,
found models, and the selection including the reason.

## 5. Summarize Your First Text

Create a text file `bericht.txt` with a few sentences, for example a short
paragraph about an incident. Summarize it:

```sh
lm-text summarize bericht.txt
```

On stdout, a summary in three to five sentences appears in the language of the
text. If the text is long, `lm-text` splits it automatically and condenses it in
several rounds. Without a file, the command reads `stdin`:

```sh
cat bericht.txt | lm-text summarize
```

## Next Steps

- [Manage Models](../how-to/manage-models.md): catalog, custom directories,
  individual model files.
- [Process Text](../how-to/process-text.md): translate, tag,
  categorize, route.
- [Commands](../reference/commands.md) and [JSON Contract](../reference/json-contract.md):
  all options and machine-readable output.
- [Model Selection](../explanation/model-selection.md): why which model is chosen.
- [Security](../explanation/security.md): trust boundaries and protection mechanisms.
