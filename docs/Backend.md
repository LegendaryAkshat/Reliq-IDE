# Backend (Rust Crates)

All workspace members from root `Cargo.toml`. No crate depends on UI.

## Data flow

```mermaid
flowchart LR
  index["workspace index"] --> estate["estate-engine build"]
  estate --> cache["cache-db SQLite"]
  cache --> graph["graph queries"]
  graph --> retrieval["retrieval"]
  retrieval --> ai["ai chat"]
  planner["planner"] --> agents["agents execute"]
  agents --> memory["memory fingerprints"]
```

## Infrastructure

| Crate | Responsibility |
|-------|----------------|
| `core` | Domain types, artifacts, errors, platform version |
| `config` | `RELIQ_ENV`, log level, hardware limits |
| `logging` | Structured tracing subscriber |
| `utils` | Shared helpers, identifiers |
| `api` | In-process router (`dispatch`) |
| `cache-db` | SQLite WAL cache, viewer cache, vectors |

## Parsing & viewing

| Crate | Responsibility |
|-------|----------------|
| `cobol-engine` | COBOL AST, copybooks, CALL/SQL extraction |
| `jcl-engine` | JCL AST, PROC/INCLUDE expansion |
| `estate-engine` | Multi-engine indexer, `EstateSnapshot` |
| `viewer` | Outline, COBOL/JCL flow HTML, previews |

## Graph & knowledge

| Crate | Responsibility |
|-------|----------------|
| `graph` | Dependency queries, impact, search, semantic IR |
| `graph-algorithms` | Cycles, SCC, reachability (storage-agnostic) |
| `knowledge` | Documents, provenance, snapshots |
| `knowledge-graph` | Property graph store, traversal |
| `entity-resolution` | Canonical entity pipeline |
| `document-ingestion` | Git history, local file adapters |
| `document-processing` | Chunking, metadata |

## AI pipeline

| Crate | Responsibility |
|-------|----------------|
| `retrieval` | Hybrid lexical + graph + vector orchestration |
| `evidence-engine` | Evidence bundles, ranking, explanation |
| `ai` | Graph RAG, LLM providers, answer sanitize |
| `planner` | Deterministic `ExecutionPlan` |
| `agents` | Specialist agents, stage executor, events |
| `memory` | Execution fingerprints, artifact reuse |

## Operations

| Crate | Responsibility |
|-------|----------------|
| `workspace` | Project registration, file tree, references |
| `terminal` | TN3270 session facade, simulator |
| `lib3270-ffi` | Dynamic lib3270 DLL loading |
| `runtime` | `MockRuntime` (mainframe adapter planned) |
| `jobs` | Job route handlers |
| `datasets` | Dataset route handlers |
| `auth` | Authentication facade |
| `updater` | Application update facade |

## Deep architecture

- [PLATFORM_ARCHITECTURE.md](PLATFORM_ARCHITECTURE.md) — planner → execution contracts
- [adr/README.md](adr/README.md) — decision records
- [API.md](API.md) — HTTP routes per crate

## Desktop embedding

Tauri app crate: `apps/desktop/src-tauri` — IPC commands invoke `reliq_api` and services.
