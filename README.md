# nido-graphrag

[![Crates.io](https://img.shields.io/crates/v/nido-graphrag.svg)](https://crates.io/crates/nido-graphrag)
[![docs.rs](https://docs.rs/nido-graphrag/badge.svg)](https://docs.rs/nido-graphrag)

Knowledge graph builder from seed text — entity extraction, relation
classification, and `petgraph`-backed persistence. Part of the
[nido](https://github.com/nash87/nido) AI engineering platform.

## What it does

Turns unstructured seed text into a typed knowledge graph:

- **Entity extraction** + **relation classification**, prompt-driven — the
  prompts are first-class assets (`src/prompts/`), not hard-coded strings.
- **`petgraph`** in-memory graph with `serde` persistence.
- **Hybrid retrieval** — combines graph structure with the underlying text.
- **Ingest → build → pipeline** stages, plus **export** and a **`clap` CLI**.

It pairs with [`nido-knowledge-graph`](https://github.com/nash87/nido-knowledge-graph)
(the storage seam) but does not depend on it — graphrag persists via `petgraph`.

## Install

```toml
[dependencies]
nido-graphrag = "0.1"
```

## License

Licensed under the [Apache License, Version 2.0](LICENSE).

## Related crates

- [`nido`](https://github.com/nash87/nido) — the Rust-native AI engineering platform
- [`nido-knowledge-graph`](https://github.com/nash87/nido-knowledge-graph) — KgStore storage seam
- [`nido-output-contract`](https://github.com/nash87/nido-output-contract) — the `nido.output.v1` envelope
