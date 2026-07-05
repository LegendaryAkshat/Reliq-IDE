# Dashboard Workspace

**ID:** `dashboard`  
**File:** `application/WorkspaceDashboard.tsx`

## Purpose

Estate hub after opening a project: metrics, build/RAG status, quick-launch tiles to other workspaces, guided tour entry.

## Layout

- `PageHeader` + metric strip (`MetricCard`)
- Build progress and RAG status chips
- Workspace quick-launch grid
- Links to reindex / estate rebuild

## API calls

| Method | Path | Status |
|--------|------|--------|
| `estateStatus` | `GET .../estate/status` | Implemented |
| `health` | `GET /health` | Implemented |
| `ragStatus` | `GET .../rag/status` | Implemented |
| `dashboard` | `GET .../dashboard` | Implemented |

## Real vs mock

All calls use real Rust backends (estate cache, graph stats).

## Related workspaces

Entry point to Editor, Dependency Graph, Investigation, Settings.

## Gaps

None significant for local estate workflows.
