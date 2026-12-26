# ADR 0001: Inferenz mit llama-cpp-2

> [English](0001-inference-llama-cpp-2.md) | Deutsch

Status: angenommen, 2026-12-25

## Kontext

Die Werkzeuge erzeugen Text mit lokalen Modellen, primär auf macOS (Metal) und
sekundär auf Linux (nur CPU). `docs/models.md` nennt Candle, mistral.rs und
llama-cpp-2 als Kandidaten.

## Entscheidung

`lm-core` nutzt `llama-cpp-2` mit GGUF-Modellen, auf macOS mit dem Feature `metal`.
JSON-Ausgaben werden über Grammatiken erzwungen (Feature `common`).

## Gründe

- Eine Bibliothek deckt Metal und CPU sowie alle empfohlenen GGUF-Modelle ab.
- Ein JSON-Schema lässt sich direkt in eine Grammatik umwandeln.

## Folgen

- Der Bau braucht CMake, einen C++-Compiler und libclang.
- Version 0.1.x garantiert keine stabile API. Sie ist exakt gepinnt, nur
  `engine.rs` kennt sie, alles andere nutzt den Trait `Generator`.
- Safetensors-Modelle für Embeddings und Klassifikation brauchen später Candle.
- MLX-Modelle laufen nicht eingebettet, sie bräuchten oMLX als Dienst.
