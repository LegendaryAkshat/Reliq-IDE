# Welcome Screen

Project registration and estate bootstrap before entering the IDE.

## Route

| Path | Page | Component |
|------|------|-----------|
| `/welcome` | `pages/welcome-page.tsx` | `WelcomeScreen` |

## Purpose

- Pick or register a local estate folder (COBOL/JCL/copybooks)
- Trigger index + estate build + optional RAG ensure
- Show recent workspaces
- Shortcut to CardDemo sample estate

## Key file

`application/WelcomeScreen.tsx`

## API calls

| Client method | Path | Status |
|---------------|------|--------|
| `registerProject` | `POST /v1/projects/register` | Implemented |
| `reindex` | `POST /v1/projects/{id}/reindex` | Implemented |
| `estateBuild` | `POST /v1/projects/{id}/estate/build` | Implemented |
| `ragEnsure` | `POST /v1/projects/{id}/rag/ensure` | Partial (needs OpenAI key for vectors) |
| `waitForBackendDetailed` | `GET /health` | Implemented |

## Flow

1. User selects folder → `registerProject` returns `projectId`
2. Store updated via `workspace-store` (`setProject`)
3. Optional reindex + estate build (progress shown in UI)
4. Navigate to `/workspace` when `projectId` is set

## Known gaps

- Sample estate path may be hardcoded for CardDemo — see [TODO/static-hardcoded.md](../TODO/static-hardcoded.md)
- `pages/workspace-page.tsx` is a legacy alternate picker (not in router)

## Related

- [Workflows](Workflows.md) — first-run flow
- [workspaces/dashboard.md](workspaces/dashboard.md) — landing workspace after open
