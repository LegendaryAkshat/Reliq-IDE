# API Reference

Canonical HTTP-style API dispatched by `reliq_api::dispatch` in `crates/api/src/router.rs`. The desktop UI calls endpoints via Tauri `call_codebase_api` (`apps/desktop/src/api/client.ts`).

## Request flow

```mermaid
flowchart LR
  ui["React workspace"] --> client["api/client.ts"]
  client -->|"full-local"| tauri["call_codebase_api"]
  client -->|"remote URL"| http["RELIQ Server HTTP"]
  tauri --> dispatch["reliq_api::dispatch"]
  http --> dispatch
  dispatch --> crates["Workspace / Estate / AI / Terminal / ..."]
```

### Remote server

When `useRemoteApi` is enabled in Settings (or `VITE_RELIQ_SERVER_URL` is set), the client calls the licensed HTTP server (`apps/server`, default port `8787`) instead of in-process Tauri dispatch.

| Header | Purpose |
|--------|---------|
| `Authorization: Bearer <token>` | JWT from `POST /v1/auth/token` or your IdP |

Public routes (no auth when `RELIQ_AUTH_REQUIRED=0`): `GET /health`, `POST /v1/auth/token`.

On-prem packaging: `deploy/docker/docker-compose.yml`, `deploy/helm/reliq-server/`.

Full deployment guide: [Deployment.md](Deployment.md).

**Status legend:** `implemented` | `partial` | `mock` | `deferred`

---

## Auth (server)

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| POST | `/v1/auth/token` | implemented | License key → JWT (`reliq-auth`) |
| POST | `/v1/auth/validate` | implemented | Validate Bearer token |

Request body for token exchange:

```json
{ "license_key": "…", "subject": "desktop-client" }
```

Response:

```json
{
  "access_token": "…",
  "token_type": "Bearer",
  "tenant_id": "default",
  "features": ["indexing", "search", "chat", "agents"]
}
```

---

## Health & settings

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| GET | `/health` | implemented | Inline health + AI/RAG/memory summary |
| GET | `/v1/settings/ai` | implemented | Masked AI settings |
| PUT | `/v1/settings/ai` | implemented | Persist AI settings |
| POST | `/v1/settings/ai/test` | implemented | Provider connectivity test |

**Workspaces:** [settings](workspaces/settings.md), [diagnostics](workspaces/diagnostics.md)

---

## Projects (registration)

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| POST | `/v1/projects/register` | implemented | `reliq-workspace` |
| GET | `/v1/projects/connections` | mock | Static connection list |
| * | `/v1/projects/connections/{id}/connect` | mock | `MockRuntime` |

**Workspaces:** [Welcome](Welcome.md), [connections](workspaces/connections.md)

---

## Workspace & files

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| GET | `/v1/projects/{id}/workspace` | implemented | Workspace + cache stats |
| GET | `/v1/projects/{id}/tree` | implemented | Indexed file tree |
| GET | `/v1/projects/{id}/file` | implemented | File read |
| PUT | `/v1/projects/{id}/file` | implemented | File save |
| GET | `/v1/projects/{id}/file/outline` | implemented | `reliq-viewer` symbols |
| GET | `/v1/projects/{id}/file/references` | implemented | Cross-references |
| GET | `/v1/projects/{id}/viewer` | implemented | COBOL/JCL flow HTML |
| POST | `/v1/projects/{id}/reindex` | implemented | Index cache rebuild |

**Workspaces:** [editor](workspaces/editor.md)

---

## Estate & graph

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| GET | `/v1/projects/{id}/estate/status` | implemented | Build job status |
| POST | `/v1/projects/{id}/estate/build` | implemented | `reliq-estate-engine` |
| GET | `/v1/projects/{id}/estate/entry-program` | implemented | Entry program picker |
| GET | `/v1/projects/{id}/estate/graph` | implemented | Snapshot entities/edges |
| GET | `/v1/projects/{id}/entity` | implemented | Entity lookup |
| GET | `/v1/projects/{id}/dashboard` | implemented | Dashboard aggregates |
| GET | `/v1/projects/{id}/dependency/subgraph` | implemented | Subgraph builder |

**Workspaces:** [dashboard](workspaces/dashboard.md), [dependency-graph](workspaces/dependency-graph.md), [program-explorer](workspaces/program-explorer.md)

---

## Search & intelligence

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| POST | `/v1/projects/{id}/search_business_logic` | implemented | `reliq-graph` |
| POST | `/v1/projects/{id}/find_entry_points` | implemented | Entry discovery |
| POST | `/v1/projects/{id}/impact_analysis` | implemented | Impact analysis |
| GET | `/v1/projects/{id}/program/intelligence` | implemented | Program scoring |
| POST | `/v1/projects/{id}/build_semantic_ir` | partial | Semantic IR (estate-dependent) |

**Workspaces:** [search](workspaces/search.md), [entry-points](workspaces/entry-points.md), [investigation](workspaces/investigation.md)

---

## Knowledge

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| GET | `/v1/projects/{id}/knowledge/inventory` | implemented | Estate inventory |
| GET | `/v1/projects/{id}/knowledge/feedback` | implemented | Feedback list |
| POST | `/v1/projects/{id}/knowledge/feedback` | implemented | Apply feedback |
| GET | `/v1/projects/{id}/knowledge/neo4j-export` | implemented | Cypher export |

**Workspaces:** [knowledge-base](workspaces/knowledge-base.md)

---

## Chat, RAG, agents, memory

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| POST | `/v1/projects/{id}/chat` | implemented | `reliq-ai` (graph fallback without key) |
| POST | `/v1/projects/{id}/chat/stream` | partial | Buffered JSON, not true SSE |
| GET | `/v1/projects/{id}/rag/status` | implemented | Vector index status |
| POST | `/v1/projects/{id}/rag/ensure` | partial | Needs OpenAI key for embeddings |
| POST | `/v1/projects/{id}/agents/execute` | implemented | Agent pipeline |
| GET | `/v1/projects/{id}/memory/status` | implemented | `reliq-memory` |
| GET | `/v1/projects/{id}/memory/runs` | implemented | Run history |
| GET | `/v1/projects/{id}/memory/artifacts` | implemented | Artifact search |
| GET | `/v1/projects/{id}/memory/metrics` | implemented | Reuse metrics |
| GET | `/v1/projects/{id}/memory/settings` | implemented | Memory settings |
| POST | `/v1/projects/{id}/memory/clear-reuse` | implemented | Clear reuse cache |

**Workspaces:** [investigation](workspaces/investigation.md), [execution-memory](workspaces/execution-memory.md)

---

## Project jobs & datasets

| Method | Path | Status | Backend |
|--------|------|--------|---------|
| GET | `/v1/projects/{id}/jobs/explorer` | partial | Estate + mock JES metadata |
| GET | `/v1/projects/{id}/jobs/{jobId}/spool` | partial | Mock spool sections |
| POST | `/v1/projects/{id}/jobs/{jobId}/rerun` | mock | Mock rerun |
| GET | `/v1/projects/{id}/datasets/explorer` | implemented | Estate dataset entities |
| GET | `/v1/projects/{id}/datasets/{name}/detail` | implemented | Dataset detail |
| GET | `/v1/projects/{id}/datasets/{name}/permissions` | implemented | Permissions view |

**Workspaces:** [jobs](workspaces/jobs.md), [spool](workspaces/spool.md), [datasets](workspaces/datasets.md)

> **Not the same as** top-level `/datasets/*` and `/jobs/*` routes below.

---

## Top-level terminal, datasets, jobs

Delegated to subsystem routers (often mock or simulator):

| Prefix | Status | Notes |
|--------|--------|-------|
| `/terminal/*` | partial | `connect`, `screen`, `input`, `aid`, `logon`, `ftp-connect`, `cics`, `wait-for` — simulator or lib3270 |
| `/datasets/*` | deferred | Live FTP when connected; not used by project explorer |
| `/jobs/*` | mock | Static JES-style responses |

**Workspaces:** [terminal](workspaces/terminal.md), [compile](workspaces/compile.md)

---

## Client & tests

- TypeScript client: `apps/desktop/src/api/client.ts`
- Smoke tests: `crates/api/tests/smoke.rs`
- Gap audit: [TODO/mock-apis.md](../TODO/mock-apis.md), [TODO/partial-behavior.md](../TODO/partial-behavior.md)

## Related

- [IPC](IPC.md) — Tauri commands
- [Backend](Backend.md) — Rust crates behind routes
