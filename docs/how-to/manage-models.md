# Manage Models

English | [Deutsch](manage-models_de.md)

This guide shows how to list models, download them, and give a tool a custom
model directory or a single file. The catalog and exact selection rules are in the
[reference](../reference/models.md).

## Check the Catalog

`lm-models list` shows each catalog model with suitability for this hardware and the path
of the best existing file that fits the memory budget, otherwise `-`:

```sh
export LM_MODELS_DIR=/path/to/gguf
lm-models list
lm-models list --models-dir /path/to/gguf
```

Without `LM_MODELS_DIR` and without `--models-dir`, `lm-models list` still shows the catalog,
but no existing files. „empfohlen“ (recommended) is shown on the first model that matches the hardware,
„geeignet“ (suitable) on other matching ones, „nicht empfohlen“ (not recommended) on the rest.

Which model the tools would actually use is shown by `lm-text models`
(similarly `lm-log models`, `lm-db models`, `lm-git models`, `lm-route models`,
`lm-web models`):

```sh
lm-text models
```

## Download a Model

Create the model directory beforehand; `lm-models` does not create it. Then, with
`--dry-run`, you first see which files would be downloaded:

```sh
lm-models download --dry-run
lm-models download Qwen3-8B --quant Q4_K_M --dry-run
lm-models download Qwen3-8B --quant Q4_K_M
```

Without a name, `lm-models download` takes the model recommended for the hardware. Without
`--quant`, it chooses the quantization according to the same rules as the tools. A
`--quant` value must appear as a whole name segment; case does not
matter. The status in the output is `planned`, `downloaded`, or `present`.

The target is `<model directory>/<lowercase catalog name>/`. Another
call resumes an interrupted download and checks the checksum. An existing
file with different content remains untouched; details are under
[Download Verification](../explanation/security.md#download-verification).

## Custom Directory or Custom File

`--models-dir` overrides `LM_MODELS_DIR`. With `--model`, you use exactly one
GGUF file and bypass selection; the file must have a chat template:

```sh
LM_MODELS_DIR=/path/to/gguf lm-text models
lm-text summarize bericht.txt --models-dir /path/to/gguf
lm-text summarize bericht.txt --model /path/to/gguf/mein-modell.gguf
```

The options apply to all tools. See also [Commands](../reference/commands.md)
and [Model Selection](../explanation/model-selection.md).
