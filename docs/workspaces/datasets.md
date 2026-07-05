# Datasets Workspace

**ID:** `dataset`  
**File:** `workspaces/DatasetExplorer/index.tsx`

## Purpose

Browse datasets from estate + workspace tree: detail, file preview, permissions, cross-links; open sources in editor.

## Layout

- Dataset list + detail pane
- `DatasetEstatePanel` cross-links
- Preview opens editor tab

## API calls

| Method | Path | Status |
|--------|------|--------|
| `datasetsExplorer` | `GET .../datasets/explorer` | Implemented |
| `datasetDetail` | `GET .../datasets/{name}/detail` | Implemented |
| `datasetPermissions` | `GET .../datasets/{name}/permissions` | Implemented |
| `file` | `GET .../file` | Implemented |
| `fileReferences` | `GET .../file/references` | Implemented |

## Real vs mock

Project-scoped explorer uses **real** estate entities. Top-level `/datasets/*` FTP routes are separate (live FTP when connected).

## Related

[editor.md](editor.md), [knowledge-base.md](knowledge-base.md)

## Gaps

Live catalog from mainframe FTP without local estate — deferred.
