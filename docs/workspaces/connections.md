# Connections Workspace

**ID:** `connection`  
**File:** `workspaces/ConnectionManager/index.tsx`

## Purpose

Manage saved mainframe LPAR connections (localStorage + backend registry); connect via TN3270/FTP.

## Layout

- Connection list with status chips
- Add/edit connection forms
- Connect / disconnect actions

## API calls

| Method | Path | Status |
|--------|------|--------|
| `connections` | `GET /v1/projects/connections` | Partial (mock profiles) |
| `connectionConnect` | `POST .../connections/{id}/connect` | Mock |
| `terminalConnect` | `POST /terminal/connect` | Partial |
| `terminalFtpConnect` | `POST /terminal/ftp-connect` | Partial |

## Real vs mock

Static mock connections (`reliq-dev`, `reliq-test`) until mainframe runtime adapter lands.

## Related

[terminal.md](terminal.md), [Splash.md](../Splash.md), [Configuration.md](../Configuration.md)

## Gaps

Real connection registry — P0 in TODO.
