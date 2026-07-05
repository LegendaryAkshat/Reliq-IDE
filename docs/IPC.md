# Tauri IPC

Boundary between the React renderer and Rust backend (`apps/desktop/src-tauri`).

## Primary gateway

| Command | Module | Status | Purpose |
|---------|--------|--------|---------|
| `call_codebase_api` | `lib.rs` | **implemented** | All `api/client.ts` HTTP-style calls + splash terminal connect |
| `get_repo_root` | `lib.rs` | implemented | Resolve monorepo root |
| `close_splashscreen` | `lib.rs` | implemented | Focus main window, close splash |

`call_codebase_api` routes TN3270 actions through lib3270 when applicable; otherwise `reliq_api::dispatch`.

## lib3270 FFI commands

| Command | Purpose |
|---------|---------|
| `connect_mainframe` | Live TN3270 connect by host |
| `handle_xterm_key` | Keyboard/PF input to live session |

Used when live 3270 path is active (`RELIQ_LIVE_3270` or successful direct connect).

## Settings & diagnostics

| Command | Module | Status | Used by |
|---------|--------|--------|---------|
| `get_settings` | `commands/settings.rs` | implemented | `ipc-service.ts` |
| `get_diagnostics` | `commands/diagnostics.rs` | implemented | `ipc-service.ts` |
| `health_check` | `commands/diagnostics.rs` | implemented | `ipc-service.ts` |

## Placeholder stubs

| Command | Module | Returns |
|---------|--------|---------|
| `get_terminal_status` | `commands/terminal.rs` | `{ status: "ready", session_count: 0 }` |
| `list_terminal_sessions` | `commands/terminal.rs` | `[]` |
| `get_jobs_status` | `commands/jobs.rs` | `{ status: "ready", active_jobs: 0 }` |
| `list_jobs` | `commands/jobs.rs` | `[]` |
| `get_datasets_status` | `commands/datasets.rs` | Status facade |
| `list_datasets` | `commands/datasets.rs` | `[]` |
| `get_workspace_status` | `commands/workspace.rs` | Status facade |
| `list_workspaces` | `commands/workspace.rs` | `["default"]` |

IDE workspaces use **`call_codebase_api`** instead of these list commands today.

## Frontend IPC service

`apps/desktop/src/services/ipc-service.ts`:

- `fetchDiagnostics`
- `fetchSettings`
- `fetchHealthCheck`

## Command modules

```
src-tauri/src/commands/
├── mod.rs
├── diagnostics.rs
├── datasets.rs
├── jobs.rs
├── settings.rs
├── terminal.rs
└── workspace.rs
```

## Related

- [API](API.md) — routes behind `call_codebase_api`
- [TODO/tauri-ipc-stubs.md](../TODO/tauri-ipc-stubs.md) — gap notes
