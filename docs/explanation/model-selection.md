# Model Selection

> English | [Deutsch](model-selection_de.md)

The tools work with local GGUF models via `llama-cpp-2` (see
[ADR 0001](../adr/0001-inference-llama-cpp-2.md)). This page explains why the selection is
structured this way. The exact values, the quantization ranking, and the rules for
file names are in the [reference](../reference/models.md#selection-rules).

## Memory Budget

Part of the RAM remains free for the operating system and other programs. Therefore, the
selection uses only a fraction of the detected RAM as its budget: on Apple Silicon with Metal
a higher share than on the CPU. The share and the formula are in
[Hardware and Memory Budget](../reference/models.md#hardware-and-memory-budget).

The check always considers the requirement of the model plus KV cache for the full context, not just
the file size. A model that fits into RAM as a file but exceeds the budget with the KV cache
is not selected. This protects against the model exceeding memory when loading
or during a long response.

## Ranking

The order in `models.toml` is the quality ranking. From top to bottom, the
first model that is suggested on this hardware and for which a file exists
that fits the budget is taken. On Metal, larger models are preferred; if one is
unavailable because it is missing or too large, the search moves to the next catalog model.

Which models a hardware suggests at all depends on the stored minimum RAM.
For the CPU, minimum values are missing for the large models; they are considered too slow
there and are skipped. The 10% tolerance on the RAM value is in the
[reference](../reference/models.md#hardware-and-memory-budget); it catches slightly
differing RAM reports.

`--model DATEI` bypasses the entire selection. This is intended for custom or
non-catalog models. The file must contain a chat template.

## Context and Chunking

The KV cache grows with the context length. The memory requirement of a model is therefore
file size plus `kv_kib_per_token` times context. The selection uses the full
context size. If the context is not enough for a long text, the tasks split the
text losslessly into chunks or condense it in several rounds; this is described in the
[runtime flow](../arc42.md#6-runtime-view).

## Quantization

Quantizations store the weights with fewer bits and thus make the
file smaller. On Metal, the model has more room for quality after selection, so high
levels like `q8_0` come first there. On the CPU, speed matters, so
smaller levels like `q4_k_m` come first. The exact order per hardware is in
[Selection Rules](../reference/models.md#selection-rules).

Unknown quantization names are not excluded; they end up behind all
known levels. Files whose name contains `base` after the
pattern are not considered chat models and are skipped.
`lm-models download` uses the same ranking for
file selection on the network so that what is downloaded is what the tools will later choose.

## No Matching Model

If the selection finds no file, that is a model error. The text names the number of
checked files, the model recommended for the hardware, and `--model`. The `models`
command shows hardware, budget, and all found models including the selection. This way you
can see whether the directory or the model is missing. `lm-models list` shows the catalog with suitability. For multi-GPU, see
[Known Limitations](../../README.md#known-limitations).
