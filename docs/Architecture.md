# Architecture

## Overview

RELIQ follows Clean Architecture principles with strict dependency direction. The system is organized as a Cargo workspace (Rust) and npm workspace (TypeScript) monorepo.

## Dependency Flow

```
                    ┌─────────────┐
                    │   Desktop   │
                    │  (Tauri App)│
                    └──────┬──────┘
                           │
        ┌──────────────────┼──────────────────┐
        ▼                  ▼                  ▼
   ┌─────────┐       ┌──────────┐       ┌──────────┐
   │Terminal │       │Workspace │       │  Jobs    │
   └────┬────┘       └────┬─────┘       └────┬─────┘
        │                 │                   │
        └─────────────────┼───────────────────┘
                          ▼
                    ┌──────────┐
                    │   Core   │
                    └──────────┘
```

## Rust Crates

| Crate | Responsibility |
|-------|----------------|
| `core` | Domain types, shared traits, platform version |
| `config` | Type-safe environment configuration |
| `logging` | Structured tracing initialization |
| `utils` | Shared utility functions |
| `terminal` | Terminal automation facade |
| `workspace` | Workspace management facade |
| `jobs` | Background job orchestration facade |
| `datasets` | Dataset management facade |
| `graph` | Dependency graph facade |
| `ai` | AI orchestration facade |
| `auth` | Authentication facade |
| `updater` | Application update facade |

No crate depends on UI. All crates expose public APIs only.

## Frontend Architecture

Feature-based organization with shared packages:

| Package | Purpose |
|---------|---------|
| `@reliq/types` | Shared TypeScript types |
| `@reliq/theme` | Design tokens and theme utilities |
| `@reliq/shared` | Constants, logger, shared utilities |
| `@reliq/icons` | SVG icon components |
| `@reliq/ui` | Reusable UI components |

## IPC Boundary

Tauri commands serve as the boundary between the React frontend and Rust backend:

- `terminal` — Terminal session management
- `jobs` — Background job status
- `datasets` — Dataset inventory
- `workspace` — Workspace operations
- `settings` — Application configuration
- `diagnostics` — Platform health and version info

## State Management

Zustand stores hold UI state only. No business logic in stores during Phase 0.

## Configuration Environments

| Environment | Purpose |
|-------------|---------|
| `development` | Local development with debug logging |
| `testing` | Automated test runs |
| `production` | Release builds with structured logging |

Configuration is validated at startup via the `reliq-config` crate.
