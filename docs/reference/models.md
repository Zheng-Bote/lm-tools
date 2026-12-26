# Models: Catalog and Selection Rules

> English | [Deutsch](models_de.md)

This page describes the built-in model catalog and the selection rules. The reasons
behind them are under [Model Selection](../explanation/model-selection.md).

## Catalog

The ranking is the order in `crates/lm-core/src/models.toml`; the first model
is the first choice.

| Rank | Name | File Pattern | Hugging Face Repository | KV Cache (KiB per Token, F16) | Metal from (GiB RAM) | CPU from (GiB RAM) |
| ---: | :--- | :--- | :--- | ---: | ---: | ---: |
| 1 | Qwen3-8B | `qwen3-8b` | `Qwen/Qwen3-8B-GGUF` | 144 | 16 | – |
| 2 | Qwen2.5-7B-Instruct | `qwen2.5-7b-instruct` | `Qwen/Qwen2.5-7B-Instruct-GGUF` | 56 | 16 | – |
| 3 | Qwen3-4B | `qwen3-4b` | `Qwen/Qwen3-4B-GGUF` | 144 | 8 | 32 |
| 4 | Qwen2.5-3B-Instruct | `qwen2.5-3b-instruct` | `Qwen/Qwen2.5-3B-Instruct-GGUF` | 36 | 8 | 32 |
| 5 | Qwen3-1.7B | `qwen3-1.7b` | `Qwen/Qwen3-1.7B-GGUF` | 112 | 8 | 8 |
| 6 | Qwen2.5-1.5B-Instruct | `qwen2.5-1.5b-instruct` | `Qwen/Qwen2.5-1.5B-Instruct-GGUF` | 28 | 8 | 8 |

"–" means: no minimum value stored for this hardware, the model is not
suggested there. The download address in `models.toml` is
`https://huggingface.co/<Repository>`.

## Hardware and Memory Budget

- `Metal` applies only on macOS with ARM64 (`target_os = "macos"` and
  `target_arch = "aarch64"`). All other systems, including Intel Macs, compute on the CPU.
- RAM comes from `sysinfo`. The core count is the smaller value of physical
  core count and `available_parallelism`, with fallback to `available_parallelism`.
- The budget is 70% of detected RAM on Metal and 50% on the CPU. The code computes
  in whole bytes (`ram_bytes / 100 * percent`).
- A model is suggested on a hardware if the RAM is at least
  `min_ram_gib * 1024³ / 10 * 9` (10% tolerance for slightly differing
  RAM reports). If the minimum value for the current hardware is missing, the model is
  not suggested there.
- The context is 8192 tokens (`DEFAULT_CONTEXT`). The engine uses at most
  the model's trained context length (`min(8192, n_ctx_train)`).
- The memory requirement of a model is file size plus
  `kv_kib_per_token * 1024 * 8192` bytes for the KV cache.

## Selection Rules

1. The model directory is searched recursively to depth 8 for files ending in `.gguf`
   (case-insensitive). Symlinks are followed.
2. Files with `mmproj` in the name are skipped. Split models are named
   `<stem>-<part>-of-<count>.gguf`; only the first part is listed, all parts must be
   present, and their sizes are summed. Incomplete files or non-first parts are
   skipped.
3. A file name matches a catalog pattern if, lowercased, it contains the pattern
   and the rest after the pattern does not contain `base`. Base variants without a
   chat template are skipped this way.
4. The catalog order is traversed; only suggested models (hardware table)
   are eligible. Per model, all matching files that do not fit the budget with
   context are discarded. The best remaining file wins according to quantization rank:
   - Metal: `q8_0`, `q6_k`, `q5_k_m`, `q5_k_s`, `q5_0`, `q4_k_m`, `q4_k_s`, `q4_0`, `q3_k_m`
   - CPU: `q4_k_m`, `q4_k_s`, `q4_0`, `q5_k_m`, `q5_k_s`, `q5_0`, `q6_k`, `q8_0`, `q3_k_m`
   - An unknown quantization name ranks behind all listed ones.
5. The first catalog model with a matching file is selected. If there is none, the error names
   the number of found models, the first model suggested for the hardware including download address,
   and the hint to `--model`.
6. `--model FILE` bypasses selection completely. The file must exist and contain a
   chat template, otherwise loading fails with a model error.

## Download Selection (`lm-models`)

- Without a name, the first catalog model suggested for the hardware is taken. A
  name is searched case-insensitively.
- The file within a model is chosen by the same ranking and the same
  memory budget as during selection. `lm-models download` checks the suitability of the catalog model for
  the hardware only for automatic name selection, not for
  an explicitly given name. `--quant` is lowercased and must appear as a
  whole segment of the file name (separated at `-` and `.`).
- The target is `<model directory>/<lowercase catalog name>/`. The
  model directory must exist and is not created.
- The status in the output is `planned` (with `--dry-run`), `downloaded`, or `present`.
- The checks and resuming of the download are under
  [Security](../explanation/security.md#download-verification).

See also [Commands](commands.md#lm-models) and [JSON Contract](json-contract.md).
