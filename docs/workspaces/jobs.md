# Job Explorer Workspace

**ID:** `jobs`  
**File:** `workspaces/JobExplorer/index.tsx`

## Purpose

Batch job mission control: virtualized job table, status filters, spool preview, AI insight chips, rerun actions.

## Layout

- `PageHeader` + metric strip
- Virtualized job list (`@tanstack/react-virtual`)
- Bottom panel: spool preview
- `ShellPanels` with AI sidebar

## API calls

| Method | Path | Status |
|--------|------|--------|
| `jobsExplorer` | `GET .../jobs/explorer` | Partial |
| `jobSpool` | `GET .../jobs/{id}/spool` | Partial |
| `jobRerun` | `POST .../jobs/{id}/rerun` | Mock |

## Real vs mock

Hybrid: JCL entities from estate may be real; JES job metadata often from `MockRuntime`. `PAYRUN042` silent fallback documented in TODO.

## Related

[spool.md](spool.md), [compile.md](compile.md), [terminal.md](terminal.md)

## Gaps

Live mainframe job API — [TODO/implementation-priority.md](../../TODO/implementation-priority.md) P0.
