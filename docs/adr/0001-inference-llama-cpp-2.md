# ADR 0001: Inference with llama-cpp-2

> English | [Deutsch](0001-inference-llama-cpp-2_de.md)

Status: accepted, 2026-12-25

## Context

The tools generate text with local models, primarily on macOS (Metal) and
secondarily on Linux (CPU only). `docs/models.md` names Candle, mistral.rs, and
llama-cpp-2 as candidates.

## Decision

`lm-core` uses `llama-cpp-2` with GGUF models, on macOS with the `metal` feature.
JSON output is enforced through grammars (`common` feature).

## Reasons

- One library covers Metal and CPU as well as all recommended GGUF models.
- A JSON schema can be converted directly into a grammar.

## Consequences

- The build needs CMake, a C++ compiler, and libclang.
- Version 0.1.x does not guarantee a stable API. It is pinned exactly, only
  `engine.rs` knows it, everything else uses the `Generator` trait.
- Safetensors models for embeddings and classification will need Candle later.
- MLX models do not run embedded, they would need oMLX as a service.
