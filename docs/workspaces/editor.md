# Editor Workspace

**ID:** `editor`  
**File:** `workspaces/EditorWorkspace/index.tsx`

## Purpose

Multi-tab Monaco editor for COBOL, JCL, PL/I with file tree, symbol outline, references panel, save, split view, and analysis/preview modes.

## Layout

- Left: project file tree
- Center: `MonacoPane` / `EditorArea`
- Right: outline (optional)
- Bottom: references (`BottomPanelTabs`)
- `EditorAnalysisPanel` — COBOL/JCL flow viewer preview

## API calls

| Method | Path | Status |
|--------|------|--------|
| `tree` | `GET .../tree` | Implemented |
| `file` | `GET .../file` | Implemented |
| `saveFile` | `PUT .../file` | Implemented |
| `fileOutline` | `GET .../file/outline` | Implemented |
| `fileReferences` | `GET .../file/references` | Implemented |
| `viewer` | `GET .../viewer` | Implemented (via analysis panel) |

## Real vs mock

Fully backed by `reliq-workspace` and `reliq-viewer`.

## Key files

- `components/MonacoPane.tsx`, `components/EditorArea.tsx`
- `components/EditorAnalysisPanel.tsx`

## Related

[program-explorer.md](program-explorer.md), [dependency-graph.md](dependency-graph.md), [Search](search.md)

## Gaps

No inline AI completion in Monaco yet (roadmap Phase 3).
