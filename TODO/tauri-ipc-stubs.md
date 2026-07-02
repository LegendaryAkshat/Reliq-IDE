# Tauri IPC commands — placeholders

Registered in `apps/desktop/src-tauri/src/lib.rs` `invoke_handler`. Most are **not** used by IDE workspaces; diagnostics/settings use a subset.

## Implemented & used

| Command | Module | Used by |
|---------|--------|---------|
| `call_codebase_api` | `lib.rs` | All `api/client.ts` + splash terminal connect |
| `get_repo_root` | `lib.rs` | Repo path resolution |
| `get_settings` | `commands/settings.rs` | `ipc-service.ts` → settings UI |
| `get_diagnostics` | `commands/diagnostics.rs` | `ipc-service.ts` |
| `health_check` | `commands/diagnostics.rs` | `ipc-service.ts` |
| `close_splashscreen` | `lib.rs` | Splash flow |

## Placeholder stubs

| Command | Returns | Backend |
|---------|---------|---------|
| `get_terminal_status` | `{ status: "ready", session_count: 0 }` | `reliq_terminal::create_service()` — always `"ready"` |
| `list_terminal_sessions` | `[]` | Hardcoded empty |
| `get_jobs_status` | `{ status: "ready", active_jobs: 0 }` | `JobsService` stub |
| `list_jobs` | `[]` | Hardcoded empty |
| `get_datasets_status` | `{ status: "ready", dataset_count: 0 }` | `DatasetsService` stub |
| `list_datasets` | `[]` | Hardcoded empty |
| `get_workspace_status` | (workspace command) | Status facade |
| `list_workspaces` | (workspace command) | List facade |

**Files:**

- `apps/desktop/src-tauri/src/commands/terminal.rs`
- `apps/desktop/src-tauri/src/commands/jobs.rs`
- `apps/desktop/src-tauri/src/commands/datasets.rs`

## TODO

1. **Either** wire these to real session/job/dataset state from mainframe terminal + JES,
2. **Or** remove from public API and rely solely on `call_codebase_api` for consistency.
3. If kept: `DiagnosticsWorkspace` could show live `session_count` / `active_jobs` from backend.

## Frontend IPC service

`apps/desktop/src/services/ipc-service.ts` exports:

- `fetchDiagnostics`
- `fetchSettings`
- `fetchHealthCheck`

Does not call job/terminal/dataset list commands today.
