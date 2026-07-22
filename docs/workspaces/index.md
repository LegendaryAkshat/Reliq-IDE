# Workspaces

Seventeen IDE surfaces switched from the activity bar or command palette (`Ctrl+K`). No per-workspace URL — all render inside `/workspace`.

## Activity bar groups

| Group | ID | Label | Doc |
|-------|-----|-------|-----|
| — | `dashboard` | Dashboard | [dashboard.md](dashboard.md) |
| Develop | `editor` | Editor | [editor.md](editor.md) |
| Develop | `program` | Program Explorer | [program-explorer.md](program-explorer.md) |
| Develop | `dependency` | Dependency Graph | [dependency-graph.md](dependency-graph.md) |
| Develop | `search` | Search | [search.md](search.md) |
| Operations | `jobs` | Job Explorer | [jobs.md](jobs.md) |
| Operations | `spool` | Spool Viewer | [spool.md](spool.md) |
| Operations | `terminal` | Terminal | [terminal.md](terminal.md) |
| Operations | `dataset` | Datasets | [datasets.md](datasets.md) |
| Operations | `compile` | Compile | [compile.md](compile.md) |
| Intelligence | `investigation` | AI Investigation | [investigation.md](investigation.md) |
| Intelligence | `impact` | Impact | [impact.md](impact.md) |
| Intelligence | `execution-memory` | Execution Memory | [execution-memory.md](execution-memory.md) |
| Intelligence | `entrypoints` | Entry Points | [entry-points.md](entry-points.md) |
| Intelligence | `knowledge` | Knowledge Base | [knowledge-base.md](knowledge-base.md) |
| System | `connection` | Connections | [connections.md](connections.md) |
| System | `settings` | Settings | [settings.md](settings.md) |
| System | `diagnostics` | Diagnostics | [diagnostics.md](diagnostics.md) |

## Registry

`workspaces/index.tsx` — `ActiveWorkspace` switch on `activeWorkspace` from `workspace-store`.

## Per-workspace doc template

Each linked page includes: purpose, layout, API calls, real/mock status, key files, gaps.

## Related

- [Shell.md](../Shell.md) — chrome around workspaces
- [API.md](../API.md) — endpoint reference
