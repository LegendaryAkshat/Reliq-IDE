# Settings Workspace

**ID:** `settings`  
**File:** `workspaces/SettingsWorkspace/index.tsx`

## Purpose

In-IDE settings: general, **server**, appearance, editor, terminal, AI (`AiSettingsPanel`), execution memory, connections.

## Layout

Tabbed settings panels inside workspace (also reachable via legacy `/settings` route redirect).

## Server tab

Configure the licensed RELIQ analysis server (thin-client / production mode):

| UI control | Stored in | Effect |
|------------|-----------|--------|
| Use remote RELIQ Server | `settingsStore.useRemoteApi` | `api/client.ts` uses HTTP instead of Tauri |
| Server URL | `settingsStore.remoteApiUrl` | Base URL, e.g. `http://localhost:8787` |
| Bearer token | `settingsStore.authToken` | `Authorization` header on API calls |
| License key + Exchange | ephemeral | `POST /v1/auth/token` → saves token |

Persistence: `api/transport.ts` (`reliq-connection` in localStorage), mirrored in `reliq-settings`.

See [Deployment.md](../Deployment.md).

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

When remote server is enabled, all above routes hit the server over HTTP.

## Real vs mock

AI settings persist on the **server** in production (or locally in full-local dev). Theme is client-side (`graphite-dark` / `graphite-light`).

## Related

[Deployment.md](../Deployment.md), [Configuration.md](../Configuration.md), [AiSettingsPanel](../Shell.md), [execution-memory.md](execution-memory.md)

## Gaps

Consolidate duplicate settings store modules — TODO P2.
