# Architecture

## Overview

RELIQ follows Clean Architecture principles with strict dependency direction. The system is organized as a Cargo workspace (Rust) and npm workspace (TypeScript) monorepo. See [Platform Architecture](PLATFORM_ARCHITECTURE.md) for the reasoning/execution pipeline.

**Deployment:** Development uses a single Tauri binary (`full-local`). Production can split into a **thin client** (UI + terminal) and a **licensed analysis server** — see [Deployment.md](Deployment.md).

## Dependency Flow

### Development (full-local)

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

### Production (thin client + server)

```
  ┌──────────────┐     HTTPS/JWT      ┌──────────────────┐
  │ Thin client  │ ─────────────────► │ apps/server      │
  │ (Tauri UI)   │                    │ reliq_api dispatch│
  └──────┬───────┘                    └────────┬─────────┘
         │ lib3270 (local)                     │
         ▼                                     ▼
     Mainframe LPAR                    Analysis crates
```

The thin client keeps presentation, TN3270, and an offline **display cache**. Parsers, Graph RAG, agents, and LLM keys stay on the server.

## Rust Crates

| Crate | Responsibility |
|-------|----------------|
| `core` | Domain types, shared traits, artifacts, platform version |
| `config` | Type-safe environment configuration |
| `logging` | Structured tracing initialization |
| `utils` | Shared utility functions |
| `api` | In-process router (`dispatch`); also exposed over HTTP by `apps/server` |
| `display-cache` | Client-side offline snapshot store (graph/file browse) |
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
| `auth` | JWT validation, license checks, token issue (`reliq-auth`) |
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
| API client | `api/client.ts` | Typed backend calls (Tauri or HTTP) |
| API transport | `api/transport.ts` | Remote URL, auth token, license exchange |
| Display cache | `api/displayCache.ts` | Offline snapshot sync via Tauri |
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

Tauri commands in `apps/desktop/src-tauri/src/commands/` bridge the React UI to Rust services.

| Module | Responsibility |
|--------|----------------|
| `workspace` | Workspace status (local or `remote` in thin-client) |
| `terminal` | Terminal connect and screen I/O |
| `display_cache` | Offline graph/file snapshot put/get/list |
| `jobs` | Job explorer status facade |
| `datasets` | Dataset status facade |
| `settings` | Application configuration persistence |
| `diagnostics` | Platform health, version |

`call_codebase_api` in `lib.rs` dispatches to `reliq_api::dispatch` in **full-local** mode only. In **thin-client** mode, analysis routes error; the UI must use HTTP (Settings → Server). TN3270 routes always use lib3270 locally.

See [IPC.md](IPC.md) and [Deployment.md](Deployment.md).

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
