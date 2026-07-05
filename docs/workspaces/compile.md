# Compile Workspace

**ID:** `compile`  
**File:** `workspaces/CompileWizard/index.tsx`

## Purpose

Four-step wizard: pick program → compile options → submit job → complete; triggers reindex + estate rebuild after submit.

## Layout

Stepper UI with validation per step.

## API calls

| Method | Path | Status |
|--------|------|--------|
| `jobsSubmit` | `POST /jobs/submit` or project submit | Mock |
| `reindex` | `POST .../reindex` | Implemented |
| `estateBuild` | `POST .../estate/build` | Implemented |

## Real vs mock

Job submit does not reach live host compiler yet.

## Related

[jobs.md](jobs.md), [editor.md](editor.md)

## Gaps

Compile wizard → real job submit — [TODO/implementation-priority.md](../../TODO/implementation-priority.md) P1.
