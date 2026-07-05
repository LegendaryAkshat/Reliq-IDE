# Search Workspace

**ID:** `search`  
**File:** `workspaces/SearchWorkspace/index.tsx`

## Purpose

Business-logic and file search with entity-type filters, RAG/inventory status, results that open editor or dependency graph.

## Layout

- Search input + filters
- Results list with entity kind badges
- Status: RAG + knowledge inventory

## API calls

| Method | Path | Status |
|--------|------|--------|
| `searchBusinessLogic` | `POST .../search_business_logic` | Implemented |
| `knowledgeInventory` | `GET .../knowledge/inventory` | Implemented |
| `ragStatus` | `GET .../rag/status` | Implemented |
| `tree` | `GET .../tree` | Implemented |
| `health` | `GET /health` | Implemented |

## Real vs mock

Search uses `reliq-graph::search_business_logic` on indexed estate.

## Related

[investigation.md](investigation.md), [editor.md](editor.md), [dependency-graph.md](dependency-graph.md)

## Gaps

None for local estate search.
