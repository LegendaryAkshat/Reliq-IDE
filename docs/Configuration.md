# Configuration

Environment variables, persisted settings, and connection profiles.

## reliq-config (`crates/config`)

| Variable | Purpose | Default |
|----------|---------|---------|
| `RELIQ_ENV` | `development` \| `testing` \| `production` | `development` |
| `RELIQ_LOG_LEVEL` | Tracing filter | Tier-based |
| `RELIQ_INDEX_THREADS` | Index parallelism | CPU tier |
| `RELIQ_MAX_FILE_MB` | Max file size for indexing | 2–16 MiB |
| `RELIQ_MAX_REGEX_FILES` | Regex scan cap | 40–300 |
| `RELIQ_MAX_REGEX_FILE_KB` | Per-file regex limit | 128 KiB–2 MiB |

## `.env.example` (repo root)

| Variable | Purpose |
|----------|---------|
| `VITE_APP_ENV` | Frontend build environment |
| `RELIQ_MAINFRAME_HOST` | Default TN3270 host (e.g. Hercules `127.0.0.1`) |
| `RELIQ_MAINFRAME_TN3270_PORT` | TN3270 port (`3270`) |
| `RELIQ_MAINFRAME_FTP_PORT` | FTP port (`2121`) |
| `RELIQ_MAINFRAME_USER` / `RELIQ_MAINFRAME_PASSWORD` | Emulator credentials |
| `OPENAI_API_KEY` / `OPENAI_KEY` | AI provider (Settings UI preferred) |
| `ANTHROPIC_API_KEY`, `OPENROUTER_API_KEY` | Alternate providers |
| `RELIQ_APP_DATA` | Override AI settings persistence directory |
| `NEO4J_URI`, `NEO4J_USER`, `NEO4J_PASSWORD` | Optional live Neo4j |
| `RELIQ_LIVE_3270` | Set `1` for live mainframe integration tests |

Copy `.env.example` to `.env` for local overrides.

## AI settings persistence

Configured in **Settings → AI** (`AiSettingsPanel`). Stored on disk; path overridable via `RELIQ_APP_DATA`. API: `GET/PUT /v1/settings/ai`.

## Theme

Client-side only: `graphite-dark` | `graphite-light` in `lib/theme.ts`, persisted via settings workspace. Splash routes ignore theme tokens — see [Splash.md](Splash.md).

## Mainframe connection profiles

- **Splash Direct Connect** — ephemeral session from login panel
- **Connection Manager** — saved profiles in localStorage + backend `connections` API (mock list today)
- **Terminal workspace** — uses `mainframeConnection` from `workspace-store`

Helper: `lib/mainframeConnection.ts` (load/save/clear).

## Demo mode

`lib/demoMode.ts` — CardDemo / sample estate shortcuts from Welcome screen.

## Tauri settings IPC

`get_settings` returns env snapshot (app name, log level) for diagnostics UI.

## Related

- [workspaces/settings.md](workspaces/settings.md)
- [workspaces/connections.md](workspaces/connections.md)
- [TODO/static-hardcoded.md](../TODO/static-hardcoded.md)
