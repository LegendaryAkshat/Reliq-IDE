# Knowledge Base Workspace

**ID:** `knowledge`  
**File:** `workspaces/KnowledgeBaseWorkspace/index.tsx`

## Purpose

Knowledge graph admin: inventory, estate graph sample, impact analysis, feedback loop, Neo4j Cypher export, semantic IR build.

## Layout

- Inventory metrics
- Feedback list + apply form
- Export and semantic IR actions
- Impact analysis panel

## API calls

| Method | Path | Status |
|--------|------|--------|
| `knowledgeInventory` | `GET .../knowledge/inventory` | Implemented |
| `estateGraph` | `GET .../estate/graph` | Implemented |
| `knowledgeFeedback` | `GET .../knowledge/feedback` | Implemented |
| `knowledgeApplyFeedback` | `POST .../knowledge/feedback` | Implemented |
| `knowledgeNeo4jExport` | `GET .../knowledge/neo4j-export` | Implemented |
| `impactAnalysis` | `POST .../impact_analysis` | Implemented |
| `buildSemanticIr` | `POST .../build_semantic_ir` | Partial |

## Real vs mock

Feedback and export are real; semantic IR quality depends on estate completeness.

## Related

[investigation.md](investigation.md), [datasets.md](datasets.md)

## Gaps

`buildSemanticIr` wiring vs dead client paths — see TODO P2.
