# Architecture

## Overview

RELIQ follows Clean Architecture principles with strict dependency direction. The system is organized as a Cargo workspace (Rust) and npm workspace (TypeScript) monorepo. See [Platform Architecture](PLATFORM_ARCHITECTURE.md) for the reasoning/execution pipeline.

## Dependency Flow

```
                    ┌─────────────┐
                    │   Desktop   │
                    │  (Tauri App)│
                    └──────┬──────┘
                           │ IPC + api router
        ┌──────────────────┼──────────────────┐
        ▼                  ▼                  ▼
   ┌─────────┐       ┌──────────┐       ┌──────────┐
   │  api    │       │estate-   │       │ agents   │
   │ router  │       │ engine   │       │ planner  │
   └────┬────┘       └────┬─────┘       └────┬─────┘
        │                 │                   │
        └─────────────────┼───────────────────┘
                          ▼
                    ┌──────────┐
                    │   core   │
                    └──────────┘
```

## Rust Crates

| Crate | Responsibility |
|-------|----------------|
| `core` | Domain types, shared traits, artifacts, platform version |
| `config` | Type-safe environment configuration |
| `logging` | Structured tracing initialization |
| `utils` | Shared utility functions |
| `api` | In-process HTTP-like API router (UI → backend) |
| `cache-db` | SQLite storage with WAL and viewer cache |
| `cobol-engine` | COBOL parsing, copybook catalog, AST builder |
| `jcl-engine` | JCL parser, PROC/INCLUDE expander, AST builder |
| `estate-engine` | Multi-engine indexer and `EstateSnapshot` coordinator |
| `viewer` | Code preview, outline, HTML summaries |
| `graph` | Dependency graph queries and impact analysis |
| `graph-algorithms` | Cycles, components, reachability (storage-agnostic) |
| `workspace` | File-system explorer and index fingerprint manager |
| `terminal` | Terminal automation and s3270 facade |
| `lib3270-ffi` | Dynamic FFI bindings to TN3270 protocol |
| `runtime` | Local runtime executor (`MockRuntime` today) |
| `jobs` | Background job orchestration facade |
| `datasets` | Dataset catalog facade |
| `auth` | Authentication facade |
| `updater` | Application update facade |
| `knowledge` | Knowledge documents, provenance, snapshots |
| `knowledge-graph` | Property graph store and traversal |
| `entity-resolution` | Canonical entity resolution pipeline |
| `document-ingestion` | Git history and local file ingestion |
| `document-processing` | Chunking and metadata extraction |
| `evidence-engine` | Evidence bundles and explanation |
| `retrieval` | Hybrid lexical + graph + vector retrieval |
| `ai` | Graph RAG orchestration and LLM providers |
| `planner` | Deterministic task decomposition and `ExecutionPlan` |
| `agents` | Specialist agents, stage executor, runtime |
| `memory` | Execution fingerprints and artifact reuse |

No crate depends on UI. All crates expose public APIs only.

## Frontend Architecture

The desktop app (`apps/desktop/src`) is organized in layers:

| Layer | Path | Purpose |
|-------|------|---------|
| Pages & routes | `pages/`, `routes/` | TanStack Router entry points |
| Shell | `shell/` | Activity bar, bottom panels |
| Workspaces | `workspaces/` | 16 feature workspaces + registry |
| Design system | `design-system/` | Cards, graph engine, COBOL/JCL flows |
| Application | `application/` | Dashboard, welcome screen |
| Features | `features/splash/` | Branded splash and login |
| API client | `api/client.ts` | Typed backend calls via Tauri |
| Stores | `stores/` | Zustand UI and workspace state |
| Styles | `styles/globals.css` | Graphite theme tokens |

Shared npm packages:

| Package | Purpose |
|---------|---------|
| `@reliq/types` | Shared TypeScript types |
| `@reliq/theme` | Design tokens and theme utilities |
| `@reliq/shared` | Constants, logger, shared utilities |
| `@reliq/icons` | SVG icon components |
| `@reliq/ui` | Reusable UI components |

See [Frontend.md](Frontend.md) for themes, workspaces, and splash conventions.

## IPC Boundary

Tauri commands in `apps/desktop/src-tauri/src/commands/` bridge the React UI to the Rust `api` router:

| Module | Responsibility |
|--------|----------------|
| `workspace` | Workspace open, index, estate operations |
| `terminal` | Terminal connect and screen I/O |
| `jobs` | Job explorer data |
| `datasets` | Dataset inventory |
| `settings` | Application configuration persistence |
| `diagnostics` | Platform health, version, deferred integration notes |

The splash flow also invokes `call_codebase_api` for direct mainframe connect.

## State Management

- **Zustand** — Active workspace, layout, graph view mode, UI chrome
- **TanStack Query** — Server/cache data from `api/client.ts` (estate, graphs, chat, jobs)
- Business logic lives in Rust crates and API handlers; stores hold presentation state and selections

## Configuration Environments

| Environment | Purpose |
|-------------|---------|
| `development` | Local development with debug logging |
| `testing` | Automated test runs |
| `production` | Release builds with structured logging |

Configuration is validated at startup via the `reliq-config` crate.
