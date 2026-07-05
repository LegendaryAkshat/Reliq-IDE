# Dependency Graph Workspace

**ID:** `dependency`  
**File:** `workspaces/DependencyExplorer/index.tsx`

## Purpose

Interactive estate dependency graph: Guide/Expert modes, depth presets, progressive expand, program brief panel, entity picker, search, export.

## Layout

- Toolbar: layout, depth, view mode, export
- `GraphCanvasView` + minimap + legend
- Right: `ProgramBriefPanel` / `NodeInspector`
- `ProgressiveGraphLoader` for incremental merges

## API calls

| Method | Path | Status |
|--------|------|--------|
| `dependencySubgraph` | `GET .../dependency/subgraph` | Implemented |
| `entryProgram` | `GET .../estate/entry-program` | Implemented |
| `estateStatus` | `GET .../estate/status` | Implemented |
| `tree` | `GET .../tree` | Implemented |
| `programIntelligence` | via `ProgramBriefPanel` | Implemented |

## Graph UX

- **Guide mode** defaults to **vertical** (dagre) layout
- **+N expand** fetches depth-1 subgraph and `mergeChunk()`
- **Collapse** via `collapsedNodeIds` in graph store
- Clustering for large graphs in Guide mode

## Real vs mock

Subgraph and layout are real; `expandable` / `child_count` from backend drive expand affordance.

## Key files

- `design-system/graph/` — engine, nodes, layouts
- `stores/graphStore.ts`

## Related

[program-explorer.md](program-explorer.md), [entry-points.md](entry-points.md)

## Gaps

Program Explorer lacks same expand wiring.
