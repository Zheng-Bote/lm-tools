# Modelle: Katalog und Auswahlregeln

> [English](models.md) | Deutsch

Diese Seite beschreibt den eingebauten Modellkatalog und die Auswahlregeln. Die Gründe
dahinter stehen unter [Modellauswahl](../explanation/model-selection_de.md).

## Katalog

Die Rangfolge ist die Reihenfolge in `crates/lm-core/src/models.toml`; das erste Modell
ist die erste Wahl.

| Rang | Name | Dateimuster | Hugging-Face-Repository | KV-Cache (KiB je Token, F16) | Metal ab (GiB RAM) | CPU ab (GiB RAM) |
| ---: | :--- | :--- | :--- | ---: | ---: | ---: |
| 1 | Qwen3-8B | `qwen3-8b` | `Qwen/Qwen3-8B-GGUF` | 144 | 16 | – |
| 2 | Qwen2.5-7B-Instruct | `qwen2.5-7b-instruct` | `Qwen/Qwen2.5-7B-Instruct-GGUF` | 56 | 16 | – |
| 3 | Qwen3-4B | `qwen3-4b` | `Qwen/Qwen3-4B-GGUF` | 144 | 8 | 32 |
| 4 | Qwen2.5-3B-Instruct | `qwen2.5-3b-instruct` | `Qwen/Qwen2.5-3B-Instruct-GGUF` | 36 | 8 | 32 |
| 5 | Qwen3-1.7B | `qwen3-1.7b` | `Qwen/Qwen3-1.7B-GGUF` | 112 | 8 | 8 |
| 6 | Qwen2.5-1.5B-Instruct | `qwen2.5-1.5b-instruct` | `Qwen/Qwen2.5-1.5B-Instruct-GGUF` | 28 | 8 | 8 |

„–“ bedeutet: kein Mindestwert für diese Hardware hinterlegt, das Modell ist dort nicht
vorgeschlagen. Die Download-Adresse in `models.toml` ist
`https://huggingface.co/<Repository>`.

## Hardware und Speicherbudget

- `Metal` gilt nur auf macOS mit ARM64 (`target_os = "macos"` und
  `target_arch = "aarch64"`). Alle anderen Systeme, auch Intel-Macs, rechnen auf der CPU.
- Der RAM kommt aus `sysinfo`. Die Kernzahl ist der kleinere Wert aus physischer
  Kernzahl und `available_parallelism`, mit Rückfall auf `available_parallelism`.
- Das Budget beträgt auf Metal 70 % des erkannten RAM, auf der CPU 50 %. Der Code rechnet
  in ganzen Bytes (`ram_bytes / 100 * percent`).
- Ein Modell ist auf einer Hardware vorgeschlagen, wenn der RAM mindestens
  `min_ram_gib * 1024³ / 10 * 9` beträgt (10 % Toleranz für leicht abweichende
  RAM-Meldungen). Fehlt der Mindestwert für die aktuelle Hardware, ist das Modell dort
  nicht vorgeschlagen.
- Der Kontext beträgt 8192 Tokens (`DEFAULT_CONTEXT`). Die Engine nutzt davon höchstens
  die trainierte Kontextlänge des Modells (`min(8192, n_ctx_train)`).
- Der Speicherbedarf eines Modells ist Dateigröße plus
  `kv_kib_per_token * 1024 * 8192` Bytes für den KV-Cache.

## Auswahlregeln

1. Das Modellverzeichnis wird rekursiv bis Tiefe 8 nach Dateien mit der Endung `.gguf`
   (Groß-/Kleinschreibung egal) durchsucht. Symlinks werden verfolgt.
2. Dateien mit `mmproj` im Namen werden übersprungen. Geteilte Modelle heißen
   `<stamm>-<teil>-of-<anzahl>.gguf`; nur der erste Teil wird geführt, alle Teile müssen
   vorhanden sein, ihre Größen werden summiert. Unvollständige oder Nicht-Erstteile werden
   übersprungen.
3. Ein Dateiname passt zu einem Katalogmuster, wenn er klein geschrieben das Muster
   enthält und der Rest hinter dem Muster nicht `base` enthält. Base-Varianten ohne
   Chat-Vorlage werden so übersprungen.
4. Die Katalogreihenfolge wird durchgegangen; nur vorgeschlagene Modelle (Hardware-Tabelle)
   kommen in Frage. Pro Modell werden alle passenden Dateien verworfen, die mit Kontext
   nicht ins Budget passen. Die beste übrige Datei gewinnt nach Quantisierungsrang:
   - Metal: `q8_0`, `q6_k`, `q5_k_m`, `q5_k_s`, `q5_0`, `q4_k_m`, `q4_k_s`, `q4_0`, `q3_k_m`
   - CPU: `q4_k_m`, `q4_k_s`, `q4_0`, `q5_k_m`, `q5_k_s`, `q5_0`, `q6_k`, `q8_0`, `q3_k_m`
   - Ein unbekannter Quantisierungsname steht hinter allen genannten.
5. Das erste Katalogmodell mit einer passenden Datei wird gewählt. Gibt es keines, nennt
   der Fehler die Zahl der gefundenen Modelle, das erste für die Hardware vorgeschlagene
   Modell samt Download-Adresse und den Hinweis auf `--model`.
6. `--model FILE` umgeht die Auswahl vollständig. Die Datei muss existieren und eine
   Chat-Vorlage enthalten, sonst scheitert das Laden mit einem Modellfehler.

## Download-Auswahl (`lm-models`)

- Ohne Namen wird das erste für die Hardware vorgeschlagene Katalogmodell genommen. Ein
  Name wird ohne Rücksicht auf Groß-/Kleinschreibung gesucht.
- Die Datei innerhalb eines Modells wird nach derselben Rangfolge und demselben
  Speicherbudget wie bei der Auswahl gewählt. Die Eignung des Katalogmodells für die
  Hardware prüft `lm-models download` nur bei der automatischen Namenswahl, nicht bei
  einem ausdrücklich genannten Namen. `--quant` wird klein geschrieben und muss als
  ganzes Segment des Dateinamens vorkommen (getrennt an `-` und `.`).
- Das Ziel ist `<Modellverzeichnis>/<klein geschriebener Katalogname>/`. Das
  Modellverzeichnis muss existieren und wird nicht angelegt.
- Der Status in der Ausgabe ist `planned` (mit `--dry-run`), `downloaded` oder `present`.
- Die Prüfungen und das Fortsetzen des Downloads stehen unter
  [Sicherheit](../explanation/security_de.md#prüfung-von-downloads).

Siehe auch [Befehle](commands_de.md#lm-models) und [JSON-Contract](json-contract_de.md).
