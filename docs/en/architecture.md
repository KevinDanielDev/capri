# Architecture

[Español](../es/architecture.md) | English

This document describes the architecture that exists in the repository today. Future AI capabilities are intentionally not presented as implemented components.

## Workspace structure

CAPRI is a Rust workspace with three crates:

| Crate             | Type    | Current responsibility                                                                    |
| ----------------- | ------- | ----------------------------------------------------------------------------------------- |
| `capri-cli`       | Binary  | Provides the current command-line entry point and starts the core initialization flow.    |
| `capri-core`      | Library | Provides the current application initialization boundary and invokes the cognition crate. |
| `capri-cognition` | Library | Provides the current cognition initialization placeholder.                                |

The workspace uses Rust Edition 2024, Cargo resolver 3, unified workspace versioning, and Apache-2.0 licensing. The crates currently have no external Rust dependencies.

## Dependency direction

The current dependency direction is one-way:

```text
capri-cli → capri-core → capri-cognition
```

`capri-cli` depends on `capri-core`, and `capri-core` depends on `capri-cognition`. The cognition crate does not depend on the other CAPRI crates.

## Current initialization flow

1. `capri-cli` calls `capri_core::initialize()` from its `main` function.
2. `capri-core` prints its initialization message and calls `capri_cognition::initialize()`.
3. `capri-cognition` prints its initialization message and returns.

Running `cargo run -p capri-cli` therefore demonstrates the current crate boundaries and initialization order, but it does not start an AI system or connect to a model.

## Current limits

The repository does not yet implement model integration, conversations, memory, system awareness, proactive behavior, voice interaction, automation, observability, or distributed workloads. Those capabilities remain future directions and require separate reviewed issues and architectural decisions.
