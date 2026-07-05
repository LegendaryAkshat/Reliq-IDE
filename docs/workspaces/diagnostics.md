# Diagnostics Workspace

**ID:** `diagnostics`  
**File:** `workspaces/DiagnosticsWorkspace/index.tsx`

## Purpose

System health dashboard: backend ping, estate/dashboard stats, memory status, documented API endpoint list, **deferred live-mainframe integrations** section.

## Layout

- Health cards (`StatusChip`)
- Memory + estate metrics
- Endpoint reference table
- Deferred integrations callout (jobs, datasets, CICS, terminal wait-for)

## API calls

| Method | Path | Status |
|--------|------|--------|
| `health` | `GET /health` | Implemented |
| `dashboard` | `GET .../dashboard` | Implemented |
| `memoryStatus` | `GET .../memory/status` | Implemented |

## Real vs mock

Diagnostics accurately reports backend health; deferred section is documentation-only in UI.

## Related

[API.md](../API.md), [Roadmap.md](../Roadmap.md), [TODO/README.md](../../TODO/README.md)

## Gaps

None — this workspace documents gaps intentionally.
