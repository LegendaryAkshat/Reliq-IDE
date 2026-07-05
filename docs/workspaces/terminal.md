# Terminal Workspace

**ID:** `terminal`  
**File:** `workspaces/TerminalWorkspace/index.tsx`

## Purpose

Full TN3270 terminal via xterm.js: connect, logon, PF keys, AID/input, cursor updates, session disconnect.

## Layout

- Connection bar + status
- xterm canvas (black frame preserved)
- PF key row
- `MainframeConnectionDialog` for setup

## API calls

| Method | Path | Status |
|--------|------|--------|
| `terminalConnect` | `POST /terminal/connect` | Partial |
| `terminalStatus` | `POST /terminal/status` | Partial |
| `terminalLogon` | `POST /terminal/logon` | Partial |
| `terminalScreen` | `POST /terminal/screen` | Partial |
| `terminalInput` | `POST /terminal/input` | Partial |
| `terminalAid` | `POST /terminal/aid` | Partial |
| `terminalCursor` | `POST /terminal/cursor` | Partial |
| `terminalDisconnect` | `POST /terminal/disconnect` | Partial |

## Real vs mock

Two paths:

1. **Simulator** (`crates/terminal/src/session.rs`) — fake TSO/ISPF state machine (default for many flows)
2. **lib3270** — live TN3270 when `RELIQ_LIVE_3270=1` or direct connect succeeds; Tauri `connect_mainframe`, `handle_xterm_key`

## Related

[connections.md](connections.md), [Splash.md](../Splash.md) Direct Connect

## Gaps

Wire terminal workspace fully to live backend; `terminal/wait-for` deferred.
