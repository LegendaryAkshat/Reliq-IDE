# Architecture — API request flow

## Path

```
React UI (client.ts)
  → invoke("call_codebase_api", { method, path, query, body })
  → apps/desktop/src-tauri/src/lib.rs (spawn_blocking)
  → reliq-api::dispatch (crates/api/src/router.rs)
  → workspace | viewer | estate-engine | graph | ai | cache-db | runtime | terminal | jobs | datasets
```

## Single entry point

All IDE API traffic uses one Tauri command:

- **Command:** `call_codebase_api`
- **File:** `apps/desktop/src-tauri/src/lib.rs`
- **Dispatcher:** `crates/api/src/router.rs` — mirrors the Python FastAPI surface

## Route prefixes handled by router

| Prefix | Handler | Used by UI? |
|--------|---------|-------------|
| `/health` | Inline | Yes (`api.health`) |
| `/terminal/*` | `reliq-terminal::handle_terminal_route` | Splash direct-connect only |
| `/datasets/*` | `reliq-datasets::handle_datasets_route` | No (see dead-routes.md) |
| `/jobs/*` | `reliq-jobs::handle_jobs_route` | No (see dead-routes.md) |
| `/v1/projects/register` | `handle_register` | Yes |
| `/v1/projects/connections` | `MockRuntime` | Yes |
| `/v1/projects/{id}/*` | Project-scoped handlers | Yes |

## Exceptions (not via `client.ts`)

| Call | Where | Path |
|------|-------|------|
| `invoke('call_codebase_api', …)` | `splash-login-panel.tsx` | `POST /terminal/connect` |
| `invoke('get_diagnostics')` | `ipc-service.ts` | Tauri command |
| `invoke('get_settings')` | `ipc-service.ts` | Tauri command |
| `invoke('health_check')` | `ipc-service.ts` | Tauri command |

## Gap diagram

```
┌─────────────────────────────────────────────────────────────┐
│  client.ts endpoints          →  router.rs     →  Engine    │
├─────────────────────────────────────────────────────────────┤
│  workspace / IR / graph       →  ✅            →  Real      │
│  jobs explorer/spool/rerun    →  ✅            →  MockRuntime│
│  connections                  →  ✅            →  MockRuntime│
│  datasets explorer            →  ✅            →  Real       │
│  terminal (splash only)       →  ✅            →  Simulator  │
│  terminal (IDE workspace)     →  ❌ not wired  →  UI mock    │
│  /jobs/*, /datasets/* (top)   →  exists       →  Unused     │
└─────────────────────────────────────────────────────────────┘
```
