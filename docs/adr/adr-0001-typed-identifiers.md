# ADR 0001: Strongly Typed Identifiers for Domain Entities

## Status
Approved

## Context
In large enterprise codebases, representing all object identifiers as primitive types like `String` or `Uuid` introduces significant risk of parameter-swapping bugs (e.g. accidentally passing a `ChunkId` where a `DocumentId` is expected). Since Rust provides zero-cost abstractions, wrapping identifiers in distinct, domain-specific tuple structs solves this problem at compilation time.

## Decision
We wrap all UUIDs and identifier strings in domain-specific types:
- `DocumentId(pub Uuid)`
- `ChunkId(pub Uuid)`
- `RuleId(pub Uuid)`
- `SnapshotId(pub Uuid)`
- `EmbeddingId(pub Uuid)`
- `EntityId(pub String)`

These are defined in `crates/knowledge/src/ids.rs` using a macro to auto-implement serialization (`serde::Serialize`, `serde::Deserialize`), formatting (`fmt::Display`), and parsing (`FromStr`).

## Consequences
- **Compile-time Safety**: Rust compiler strictly prevents identifier swapping across internal service APIs.
- **Improved Code Readability**: Function signatures explicitly declare which identifiers they accept.
- **Slight Overhead in Instantiation**: Code needs to wrap/unwrap primitives (`DocumentId(uuid)`), which is resolved at compile time with zero runtime cost.
