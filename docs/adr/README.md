# Architecture Decision Records

Index of ADRs in `docs/adr/`. See also [PLATFORM_ARCHITECTURE.md](../PLATFORM_ARCHITECTURE.md).

## Knowledge & graph (0001–0009)

| ADR | Title | Status |
|-----|-------|--------|
| [0001](adr-0001-typed-identifiers.md) | Strongly Typed Identifiers for Domain Entities | Accepted |
| [0002](adr-0002-provenance-first-class.md) | First-Class Provenance Tracking | Accepted |
| [0003](adr-0003-async-document-adapters.md) | Asynchronous Ingestion Adapter Traits | Accepted |
| [0004](adr-0004-knowledge-pipeline-separation.md) | Pipeline Separation of Ingestion, Processing, and Representation | Accepted |
| [0005](adr-0005-storage-agnostic-graph.md) | Storage-Agnostic Graph Abstraction Layer | Accepted |
| [0006](adr-0006-graph-system-of-record.md) | Knowledge Graph as System of Record | Accepted |
| [0007](adr-0007-entity-resolution-pipeline.md) | Staged Entity Resolution Pipeline | Accepted |
| [0008](adr-0008-property-graph-model.md) | Property Graph Model for Core Graph Representation | Accepted |
| [0009](adr-0009-traversal-engine-separation.md) | Separation of Traversal Engine from Persistence | Accepted |

## Execution runtime (0025–0032)

| ADR | Title | Status |
|-----|-------|--------|
| [0025](ADR-0025.md) | Execution Never Mutates Planning Artifacts | Accepted |
| [0026](ADR-0026.md) | Prompt Building Isolated from Runtime and Planning | Accepted |
| [0027](ADR-0027.md) | Specialist Agents Registered Through AgentRegistry | Accepted |
| [0028](ADR-0028.md) | Only the `ai` Crate Interfaces with LLMs | Accepted |
| [0029](ADR-0029.md) | Cooperative Cancellation at Deterministic Checkpoints | Accepted |
| [0030](ADR-0030.md) | Execution Events as Append-Only Progress | Accepted |
| [0031](ADR-0031.md) | Stage Executor Isolation | Accepted |
| [0032](ADR-0032.md) | Execution Result Contract | Accepted |

## Agent design (0033–0040)

| ADR | Title | Status |
|-----|-------|--------|
| [0033](ADR-0033.md) | Specialist Agent Isolation | Accepted |
| [0034](ADR-0034.md) | Structured Agent Output | Accepted |
| [0035](ADR-0035.md) | Prompt Versioning | Accepted |
| [0036](ADR-0036.md) | Context Construction Isolation | Accepted |
| [0037](ADR-0037.md) | Agent Statelessness | Accepted |
| [0038](ADR-0038.md) | Execution-Centric Fingerprinting | Accepted |
| [0039](ADR-0039.md) | Synthesis Agents Consume Artifacts, Not Agents | Accepted |
| [0040](ADR-0040.md) | Artifact Immutability | Accepted |

## Infrastructure & reuse (0041–0043)

| ADR | Title | Status |
|-----|-------|--------|
| [0041](ADR-0041.md) | Retry and Timeout Enforcement | Accepted |
| [0042](ADR-0042.md) | Canonical Serialization Infrastructure | Accepted |
| [0043](ADR-0043.md) | Cache Policy & Deterministic Replay | Accepted |

## Related

- [Backend.md](../Backend.md)
- [crates/agents/src/lib.rs](../../crates/agents/src/lib.rs) — module-level ADR index
