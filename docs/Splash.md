# Splash & Login

Branded startup and authentication flow before the IDE shell.

## Routes

| Path | Page | Component |
|------|------|-----------|
| `/` | `pages/splash-page.tsx` | `SplashScreen` (`initialPhase: initializing`) |
| `/login` | `pages/login-page.tsx` | `SplashScreen` (`initialPhase: login`) |

The splash window hides the global `TitleBar` (`HIDE_TITLE_BAR` in [router.tsx](../apps/desktop/src/routes/router.tsx)).

## Key files

| File | Role |
|------|------|
| `features/splash/components/splash-screen.tsx` | Loading animation, CPU cabinet, COBOL card, phase transitions |
| `features/splash/components/splash-login-panel.tsx` | Sign In and Direct Connect forms |
| `features/splash/components/splash-initializing-overlay.tsx` | Progress overlay during init |

## Branded styling exception

Splash/login uses **hardcoded dark/gold** styling (`#020203`, `#c5a059`, `#d4af37`, `bg-black/*`) — not graphite theme tokens. See [Frontend.md](Frontend.md) and [DesignSystem.md](DesignSystem.md).

## Flow

1. **Initializing** — waits for backend via `waitForBackend` in `api/client.ts`
2. **Login phase** — `SplashLoginPanel` with two modes:
   - **Sign In** — client-side credential check (dev credentials; no real auth API yet)
   - **Direct Connect** — TN3270 connect via `POST /terminal/connect` through `call_codebase_api`
3. On success, navigates to `/welcome` or `/workspace` depending on project state
4. Tauri `close_splashscreen` shows/focuses main window

## API / IPC

| Call | Purpose |
|------|---------|
| `waitForBackend` | Poll `GET /health` until backend ready |
| `call_codebase_api` → `/terminal/connect` | Direct Connect mainframe path |
| `close_splashscreen` | Tauri command to close splash window |

## Known gaps

- Production authentication (IdP / secure credential store) — see [TODO/static-hardcoded.md](../TODO/static-hardcoded.md)
- Default dev credentials in login panel

## Related

- [Welcome](Welcome.md) — next step after login
- [Routes](Routes.md) — full route table
- [workspaces/connections.md](workspaces/connections.md) — saved LPAR profiles
