# Settings Workspace

**ID:** `settings`  
**File:** `workspaces/SettingsWorkspace/index.tsx`

## Purpose

In-IDE settings: general, appearance, editor, terminal, AI (`AiSettingsPanel`), execution memory, connections.

## Layout

Tabbed settings panels inside workspace (also reachable via legacy `/settings` route redirect).

## API calls

| Method | Path | Status |
|--------|------|--------|
| `getAiSettings` | `GET /v1/settings/ai` | Implemented |
| `saveAiSettings` | `PUT /v1/settings/ai` | Implemented |
| `testAiSettings` | `POST /v1/settings/ai/test` | Implemented |
| `memorySettings` | `GET .../memory/settings` | Implemented |
| `memoryClearReuse` | `POST .../memory/clear-reuse` | Implemented |
| `knowledgeInventory` | GET | Implemented |
| `terminalStatus` | POST | Partial |

## Real vs mock

AI settings persist to disk (`RELIQ_APP_DATA`). Theme is client-side (`graphite-dark` / `graphite-light`).

## Related

[Configuration.md](../Configuration.md), [AiSettingsPanel](../Shell.md), [execution-memory.md](execution-memory.md)

## Gaps

Consolidate duplicate settings store modules — TODO P2.
