# Entry Points Workspace

**ID:** `entrypoints`  
**File:** `workspaces/EntryPointsWorkspace/index.tsx`

## Purpose

Scored discovery of root programs and JCL jobs with confidence, reasons, and graph-path hints; jump to dependency graph.

## Layout

- Scored list with `StatusChip` confidence
- Expandable reasons
- Action: open in Dependency Graph

## API calls

| Method | Path | Status |
|--------|------|--------|
| `findEntryPoints` | `POST .../find_entry_points` | Implemented |

## Real vs mock

Uses `reliq-graph::discover_entry_points` on estate snapshot.

## Related

[dependency-graph.md](dependency-graph.md), [program-explorer.md](program-explorer.md)

## Gaps

None for indexed estates.
