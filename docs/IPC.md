# Tauri IPC

Boundary between the React renderer and Rust backend (`apps/desktop/src-tauri`).

## Build modes

| Cargo feature | `call_codebase_api` | `chat_stream_events` | Analysis crates linked |
|---------------|---------------------|----------------------|------------------------|
| `full-local` (default) | `reliq_api::dispatch` | Live Tauri events | yes |
| `thin-client` | Error (use HTTP server) | Error (use HTTP `/chat/stream`) | no |

See [Deployment.md](Deployment.md).

## Primary gateway

| Command | Module | Status | Purpose |
|---------|--------|--------|---------|
| `call_codebase_api` | `lib.rs` | **full-local only** | HTTP-style API via in-process dispatch |
| `chat_stream_events` | `lib.rs` | **full-local only** | Live chat token events (`chat://token`, `chat://done`) |
| `get_repo_root` | `lib.rs` | implemented | Resolve monorepo root (empty in thin-client) |
| `close_splashscreen` | `lib.rs` | implemented | Focus main window, close splash |

When Settings → Server has a remote URL configured, `api/client.ts` uses **HTTP** instead of `call_codebase_api` (works in both build modes).

`call_codebase_api` routes TN3270 actions through lib3270 when applicable; otherwise `reliq_api::dispatch` (full-local).

## Display cache (offline browse)

| Command | Module | Purpose |
|---------|--------|---------|
| `display_cache_put` | `commands/display_cache.rs` | Store API snapshot for offline browse |
| `display_cache_get` | `commands/display_cache.rs` | Read cached snapshot |
| `display_cache_list` | `commands/display_cache.rs` | List cache keys for a project |
| `display_cache_clear_project` | `commands/display_cache.rs` | Clear project snapshots |

Backed by `crates/display-cache` (SQLite in app data dir). Used automatically by `api/client.ts` for graph and file responses.

## lib3270 FFI commands

| Command | Purpose |
|---------|---------|
| `connect_mainframe` | Live TN3270 connect by host |
| `handle_xterm_key` | Keyboard/PF input to live session |

Used when live 3270 path is active (`RELIQ_LIVE_3270` or successful direct connect). Always local — never proxied to the analysis server.

## Settings & diagnostics

| Command | Module | Status | Used by |
|---------|--------|--------|---------|
| `get_settings` | `commands/settings.rs` | implemented | `ipc-service.ts` |
| `get_diagnostics` | `commands/diagnostics.rs` | implemented | `ipc-service.ts` |
| `health_check` | `commands/diagnostics.rs` | implemented | `ipc-service.ts` |

In thin-client mode, diagnostics report `workspace: "remote"`.

## Placeholder stubs

| Command | Module | Returns |
|---------|--------|---------|
| `get_terminal_status` | `commands/terminal.rs` | `{ status: "ready", session_count: 0 }` |
| `list_terminal_sessions` | `commands/terminal.rs` | `[]` |
| `get_jobs_status` | `commands/jobs.rs` | `{ status: "ready", active_jobs: 0 }` |
| `list_jobs` | `commands/jobs.rs` | `[]` |
| `get_datasets_status` | `commands/datasets.rs` | Status facade |
| `list_datasets` | `commands/datasets.rs` | `[]` |
| `get_workspace_status` | `commands/workspace.rs` | Status facade (`remote` in thin-client) |
| `list_workspaces` | `commands/workspace.rs` | `["default"]` |

IDE workspaces use **`call_codebase_api`** or **HTTP** instead of these list commands today.

## Frontend IPC service

`apps/desktop/src/services/ipc-service.ts`:

- `fetchDiagnostics`
- `fetchSettings`
- `fetchHealthCheck`

Remote server health: `api/client.ts` → `checkBackendReady()` calls `GET /health` on the configured server URL.

## Command modules

```
src-tauri/src/commands/
├── mod.rs
├── diagnostics.rs
├── display_cache.rs
├── datasets.rs
├── jobs.rs
├── settings.rs
├── terminal.rs
└── workspace.rs
```

## Related

- [API](API.md) — routes behind dispatch / HTTP
- [Deployment](Deployment.md) — thin client vs server
- [TODO/tauri-ipc-stubs.md](../TODO/tauri-ipc-stubs.md) — gap notes
