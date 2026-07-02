# Mock & simulated APIs

These endpoints exist in the router but use **mock or simulated** behavior. They mirror Python’s `api/mock_runtime.py` and need a real mainframe runtime adapter.

## MockRuntime (`crates/runtime/src/mock.rs`)

Used via `reliq_runtime::create_runtime()` in `router.rs`.

### Project-scoped job APIs

| Method | Path | Real part | Mock part |
|--------|------|-----------|-----------|
| GET | `/v1/projects/{id}/jobs/explorer` | JCL `jcl_job` entities from estate graph | `enrich_job()`: status, owner, queue, RC, elapsed, pipeline; fallback `PAYRUN042` if no JCL jobs |
| GET | `/v1/projects/{id}/jobs/{jobId}/spool` | Reads JCL source from workspace when entity has `source_files` | Appends fake `*** JOB COMPLETED SUCCESSFUL ***` footer |
| POST | `/v1/projects/{id}/jobs/{jobId}/rerun` | — | Returns `{jobId}R`, status `queued`, message `"Job resubmitted to mock runtime"` |

**Router:** `handle_jobs_explorer`, job spool/rerun arms in `router.rs` (~lines 224–237).

**UI consumers:**

- `workspaces/JobExplorer/index.tsx` — `jobsExplorer`, `jobSpool`, `jobRerun`
- `workspaces/SpoolViewer/index.tsx` — `jobSpool`

### Connections

| Method | Path | Behavior |
|--------|------|----------|
| GET | `/v1/projects/connections` | Static list: `reliq-dev`, `reliq-test` |
| POST | `/v1/projects/connections/{id}/connect` | Always `{ status: "connected", message: "Mock connection established" }` |

**UI consumer:** `workspaces/ConnectionManager/index.tsx` (also merges with `localStorage`; see static-hardcoded.md).

### Mock job enrichment details

`enrich_job()` seeds from job name hash:

- Statuses: `queued`, `running`, `output`, `completed`, `failed`, `scheduled`
- Fake owners: `PAYADM`, `BATCH`, `CICSUSR`, `DEV01`, `OPS`
- Fake queues: `BATCH`, `NIGHT`, `PAYROLL`, `CICS`
- `pipeline_counts()` includes synthetic `archived` count

---

## Terminal simulator (`crates/terminal/src/session.rs`)

Not `MockRuntime`, but **not real TN3270**.

| Action | Path (via router) | Behavior |
|--------|-------------------|----------|
| `connect` | `POST /terminal/connect` | Sets in-memory session; shows TSO/E logon panel |
| `disconnect` | `POST /terminal/disconnect` | Clears session |
| `status` | `POST /terminal/status` | Returns connection metadata |
| `screen`, `wait-for` | `POST /terminal/screen` | Returns 24×80 text screen + cursor |
| `send` | `POST /terminal/send` | State machine: logon → READY → ISPF menu on `[ENTER]` / `ISPF` / `[PF3]` |
| `send-fields`, `ftp-connect`, `cics` | — | Return `{ status: "ok" }` only |

**UI usage:**

- **Splash:** `splash-login-panel.tsx` calls `POST /terminal/connect` on mainframe direct connect
- **IDE Terminal workspace:** Does **not** use this API — uses client-side `MOCK_3270` in xterm (see static-hardcoded.md)

---

## Missing: mainframe runtime adapter (Python has it, Rust does not)

Python reference: `AI_Code_Analyzer/api/runtime_adapter.py`

| Python | Rust |
|--------|------|
| `MockRuntimeAdapter` | `MockRuntime` ✅ |
| Remote mainframe runtime adapter | **Not implemented** |
| `RELIQ_MAINFRAME_API_URL` env (planned) | **Not implemented** |

### Implementation TODO

1. Add `crates/runtime/src/mainframe.rs` (or `adapters/mainframe.rs`) implementing the same trait surface as `MockRuntime`:
   - `list_connections`, `connect`, `rerun_job`, `generate_spool`, `enrich_job`, `pipeline_counts`
2. Add env/config: `RELIQ_USE_MAINFRAME_API`, `RELIQ_MAINFRAME_API_URL`.
3. Replace `create_runtime()` factory to select mainframe adapter vs mock (see `reliq-runtime/src/lib.rs`).
4. Update Connection Manager copy when real mainframe API is wired.

---

## Service facades (stubs, not API routes)

| Crate | File | Status |
|-------|------|--------|
| `reliq-jobs` | `crates/jobs/src/service.rs` | `JobsService { status: "ready" }` only |
| `reliq-datasets` | `crates/datasets/src/service.rs` | `DatasetsService { status: "ready" }` only |

These back Tauri status commands, not the main API surface.
