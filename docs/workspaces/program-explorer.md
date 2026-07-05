# Program Explorer Workspace

**ID:** `program`  
**File:** `workspaces/ProgramExplorer/index.tsx`

## Purpose

Semantic program intelligence for a selected entity: navigator, risk/impact metrics, mini dependency graph, program doc export, dashboard context.

## Layout

- `ProgramNavigator` entity picker
- Metric strip + `ProgramBriefPanel`
- `GraphCanvasView` mini graph
- Export / open-in-editor actions

## API calls

| Method | Path | Status |
|--------|------|--------|
| `programIntelligence` | `GET .../program/intelligence` | Implemented |
| `entryProgram` | `GET .../estate/entry-program` | Implemented |
| `dashboard` | `GET .../dashboard` | Implemented |
| `dependencySubgraph` | `GET .../dependency/subgraph` | Implemented |
| `tree` | `GET .../tree` | Implemented |
| `health` | `GET /health` | Implemented |

## Real vs mock

Real graph scoring and estate queries. `ProgramBriefPanel` may fall back to `entity` API for inspector data.

## Related

[dependency-graph.md](dependency-graph.md), [investigation.md](investigation.md)

## Gaps

Progressive graph expand not wired here (only Dependency Explorer) — deferred Phase 5.
