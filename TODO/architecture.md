# Architecture — API request flow

## Paths

### full-local (development default)

```
React UI (client.ts)
  → invoke("call_codebase_api", { method, path, query, body })
  → apps/desktop/src-tauri/src/lib.rs (spawn_blocking)
  → reliq-api::dispatch (crates/api/src/router.rs)
  → workspace | viewer | estate-engine | graph | ai | cache-db | runtime | terminal | jobs | datasets
```

### Remote server (production / Settings → Server)

```
React UI (client.ts)
  → fetch(RELIQ_SERVER_URL + path, { Authorization: Bearer … })
  → apps/server (Axum)
  → reliq-api::dispatch (same router)
  → (same crates as above)
```

### thin-client Tauri build

`call_codebase_api` returns an error for analysis routes. UI **must** use HTTP transport.

## Entry points

| Transport | Entry | Dispatcher |
|-----------|-------|------------|
| Tauri IPC | `call_codebase_api` | `reliq_api::dispatch` (full-local only) |
| HTTP | `apps/server` Axum fallback | `reliq_api::dispatch` |
| Display cache | `display_cache_put/get` | `crates/display-cache` (client only) |

Official reference: [docs/Deployment.md](../docs/Deployment.md), [docs/API.md](../docs/API.md).

## Route prefixes handled by router

| Prefix | Handler | Used by UI? |
|--------|---------|-------------|
| `/health` | Inline | Yes (`api.health`) |
| `/v1/auth/token` | `apps/server` only | Settings → Server license exchange |
| `/v1/auth/validate` | `apps/server` only | Token validation |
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
| `invoke('display_cache_*')` | `api/displayCache.ts` | Offline snapshots |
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
│  thin-client in-process API   →  ❌            →  use HTTP  │
└─────────────────────────────────────────────────────────────┘
```
