# Investigation Workspace

**ID:** `investigation`  
**File:** `workspaces/InvestigationWorkspace/index.tsx`

## Purpose

AI chat grounded in estate: streaming responses, agent execution, business search fallback, impact analysis, program navigator context, citation cards.

## Layout

- Chat timeline with role bubbles
- Input bar with reuse banner
- `ProgramNavigator` context
- `RetrievalAnswerCards` for structured answers

## API calls

| Method | Path | Status |
|--------|------|--------|
| `chatStream` | `POST .../chat/stream` | Partial (buffered, not true SSE) |
| `chat` | `POST .../chat` | Implemented (fallback) |
| `agentsExecute` | `POST .../agents/execute` | Implemented |
| `searchBusinessLogic` | `POST .../search_business_logic` | Implemented |
| `impactAnalysis` | `POST .../impact_analysis` | Implemented |
| `ragStatus`, `knowledgeInventory` | GET | Implemented |
| `entryProgram`, `tree`, `jobsExplorer` | various | Mixed |

## Real vs mock

Without OpenAI key: deterministic graph fallback answers. With key: Graph RAG via `reliq-ai`. Stream endpoint returns single JSON blob today.

## Related

[execution-memory.md](execution-memory.md), [knowledge-base.md](knowledge-base.md), [search.md](search.md)

## Gaps

True chat streaming via Tauri events — P1 in TODO.
