# Dead routes — implemented but unused by Tauri UI

These routes are registered in `crates/api/src/router.rs` but **`apps/desktop/src/api/client.ts` never calls them**.

## Top-level `/jobs/*`

**Handler:** `reliq-jobs::handle_jobs_route` (`crates/jobs/src/routes.rs`)

| Path pattern | Response |
|--------------|----------|
| `POST /jobs/submit` | `{ job_id: "JOB01234" }` |
| `POST /jobs/submit-and-wait` | Static COBCOMP job + fake spool |
| `GET /jobs/{id}` | Single job `JOB01234` |
| `GET /jobs/{id}/dds` | Fake SYSPRINT DD |
| `GET /jobs/{id}/spool/{dd}` | `"COBOL COMPILER OUTPUT - NO ERRORS..."` |

All responses are **hardcoded static JSON** — no JES, no workspace, no mainframe API.

### Likely intent

Future **Compile Wizard** “Submit Job” flow and COBOL compile pipeline. Today `CompileWizard` only calls `reindex` + `estateBuild`.

### TODO

- **Option A:** Wire Compile Wizard to `POST /jobs/submit` once mainframe runtime/JES exists.
- **Option B:** Remove top-level `/jobs/*` if all job ops stay under `/v1/projects/{id}/jobs/*` only.
- **Option C:** Implement real submit in `handle_jobs_route` via mainframe adapter (shared with project-scoped rerun/spool).

---

## Top-level `/datasets/*`

**Handler:** `reliq-datasets::handle_datasets_route` (`crates/datasets/src/routes.rs`)

| Path pattern | Response |
|--------------|----------|
| `GET /datasets` | Static `IBMUSER.COBOL.SRC`, `IBMUSER.JCL.CNTL`, `IBMUSER.TEST.DATA` |
| `GET /datasets/{name}/members` | Canned HELLO, CUSTOMER, ALLOCATE, COMPILE members |
| `GET /datasets/{name}/canonical` | Static COBOL/JCL snippet by name pattern |
| `PUT /datasets/{name}/canonical` | `{ status: "saved" }` (no persistence) |
| `GET /datasets/{name}` | Static `dataset_content()` |

Content is **hardcoded** in `dataset_content()` — not tied to workspace or mainframe.

### Confusion with real route

| Route | Data source |
|-------|-------------|
| `GET /v1/projects/{id}/datasets/explorer` | **Real** — estate + workspace tree |
| `GET /datasets/...` | **Mock** — static IBMUSER datasets |

The IDE uses only the project-scoped explorer.

### TODO

- Document or remove top-level `/datasets/*` to avoid duplicate semantics.
- If mainframe dataset browser is needed, implement via mainframe API and call from a new UI flow (not static strings).

---

## `buildSemanticIr` — client only, no UI caller

| Item | Status |
|------|--------|
| `api.buildSemanticIr` in `client.ts` | Defined |
| `POST /v1/projects/{id}/build_semantic_ir` in router | Implemented (`reliq-graph`) |
| Any workspace/component calling it | **None** |

### TODO

- Trigger from Knowledge Base workspace on demand, or
- Remove from `client.ts` until UI exists.
