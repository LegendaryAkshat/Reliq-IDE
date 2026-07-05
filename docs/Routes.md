# Routes

TanStack Router configuration in `apps/desktop/src/routes/router.tsx`.

## Active routes

| Path | Component | Purpose |
|------|-----------|---------|
| `/` | `SplashPage` | Splash window; initializing phase |
| `/login` | `LoginPage` | Login / backend-ready gate |
| `/welcome` | `WelcomePage` | Register or open project folder |
| `/workspace` | `WorkspaceGatePage` | **Primary IDE** — wraps `AppShell`; requires `projectId` |
| `/ide` | `IdeRedirectPage` | Legacy alias → redirects to `/workspace` |
| `/settings` | `SettingsPage` | Sets workspace to `settings`, redirects to `/workspace` |
| `/about` | `AboutPage` | Standalone about card |

## Root layout

`RootComponent` renders optional Tauri `TitleBar` (hidden on `/`) and `<Outlet />` for child routes.

## Workspace switching (no URL)

Inside `/workspace`, the **activity bar** switches among 17 workspaces via Zustand `activeWorkspace`. URLs do not change per workspace. See [Shell](Shell.md) and [workspaces/index.md](workspaces/index.md).

## Legacy / unused pages

| File | Status |
|------|--------|
| `pages/workspace-page.tsx` | Alternate workspace picker; not wired in router |
| `pages/ide-page.tsx` | Duplicate gate pattern; superseded by `workspace-gate-page.tsx` |

## Navigation diagram

```mermaid
flowchart TD
  splash["/ Splash"] --> login["/login"]
  login --> welcome["/welcome"]
  welcome -->|projectId set| workspace["/workspace AppShell"]
  ide["/ide"] --> workspace
  settings["/settings"] --> workspace
```

## Related

- [Splash](Splash.md), [Welcome](Welcome.md)
- [Shell](Shell.md) — what loads at `/workspace`
