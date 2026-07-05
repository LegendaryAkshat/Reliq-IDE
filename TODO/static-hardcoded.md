# Static & hardcoded details — major update needed

Items that block production use or cause wrong UX on non-developer machines.

> **Splash branding:** Hardcoded dark/gold colors in `features/splash/` are **by design**, not cleanup debt. See [docs/Frontend.md](../docs/Frontend.md). This file tracks credentials, sample paths, and other hardcoded values that should change for production.

---

## 1. Authentication (client-only, no backend)

**File:** `apps/desktop/src/features/splash/components/splash-login-panel.tsx`

| Item | Value |
|------|-------|
| Valid login | `admin@reliq.ai` / `password123` |
| Validation | Entirely in React — no Rust/API auth route |
| Default mainframe host | `mainframe.lpar.com` |
| Default port | `23` |
| Default user | `IBMUSER` |
| Default password | `password123` |

### TODO

- Add auth API or Tauri secure credential store.
- Remove default credentials from UI copy (or gate behind dev mode).
- Integrate with enterprise SSO if required.

---

## 2. Welcome screen — sample estate path

**File:** `apps/desktop/src/application/WelcomeScreen.tsx`

```ts
const SAMPLE_ESTATE_PATH = "C:\\Github\\aws-mainframe-modernization-carddemo";
```

Hardcoded **Windows** path; fails on other machines/OS.

### TODO

- Bundle a small sample repo under `assets/sample-estate/` or download on first run.
- Use `get_repo_root()` / dialog picker only.
- Make sample card path configurable via env or settings.

---

## 3. Terminal workspace — UI mock (not backend)

**File:** `apps/desktop/src/workspaces/TerminalWorkspace/index.tsx`

- `MOCK_3270` multiline string (payroll menu ASCII art).
- PF keys show toast: *"(mock TN3270)"*.
- Session history: *"Session started — mock TN3270"*.
- **Does not call** `/terminal/screen`, `/terminal/send`, etc.

Splash **does** call `POST /terminal/connect` — IDE terminal is disconnected from Rust simulator.

### TODO

- Replace xterm mock with polling/WebSocket-style updates from `reliq-terminal`, or
- Embed real TN3270 library behind terminal crate.

---

## 4. Connection manager — dual mock layers

**File:** `apps/desktop/src/workspaces/ConnectionManager/index.tsx`

| Item | Detail |
|------|--------|
| `STORAGE_KEY` | `"legacy-studio-connections"` — rename to `reliq-connections` |
| Backend | `api.connections()` → mock Reliq dev/test |
| Local | `localStorage` merge with API list |
| UI copy | *"Mock connections stored locally. A real mainframe API will replace this mock layer."* |

### TODO

- Mainframe-backed connection CRUD.
- Persist connections in app data dir (not only localStorage).
- Rebrand storage key.

---

## 5. Compile wizard — no real compile/submit

**File:** `apps/desktop/src/workspaces/CompileWizard/index.tsx`

| Step label | Actual behavior |
|------------|-----------------|
| Select Program | UI only |
| Compile Options | UI only |
| Submit Job | Runs `api.reindex` + `api.estateBuild` only |
| Complete | Shows success after index/estate rebuild |

Footer: *"Local-first compile wizard triggers reindex and estate rebuild. Remote deploy integration coming soon."*

### TODO

- `POST /jobs/submit` (or project-scoped submit) with real COBOL compile JCL.
- Poll job status / spool from mainframe API.
- Do not label reindex as “compile” in user-facing copy unless intentional.

---

## 6. Dead / legacy UI files

| File | Issue |
|------|-------|
| `apps/desktop/src/pages/workspace-page.tsx` | Old preset workspace cards; **not wired** in router |
| `apps/desktop/src/pages/ide-page.tsx` | Redirect stub (if still present) |
| Duplicate settings stores | `settings-store` vs `settingsStore` — consolidate |

### TODO

- Delete or archive unused pages.
- Single settings store module.

---

## 7. AI configuration UX

**File:** `apps/desktop/src/workspaces/SettingsWorkspace/index.tsx`

- OpenAI key: read-only input, *"Set via OPENAI_API_KEY env"*.
- No in-app key entry, no model picker, no “test connection”.

### TODO

- Tauri-safe secret storage for API key (optional).
- Show RAG index status linked to estate build.

---

## 8. Branding remnants

| Location | Remnant |
|----------|---------|
| `ConnectionManager` | `legacy-studio-connections` key |
| Old docs/copy | “Legacy Studio”, “LS” — largely migrated to **Reliq** |

### TODO

- Grep for `legacy-studio`, `Legacy Studio`, `LS` and replace.
- Align `tauri.conf.json`, `index.html`, status bar with `APPLICATION_NAME` from `@reliq/shared`.

---

## 9. Splash mainframe connect flow

After `POST /terminal/connect`, navigates to `/workspace` with a **hardcoded** project registration path in splash handler (verify in `splash-login-panel.tsx` — may register a default workspace).

### TODO

- Document expected flow: connect → welcome → open project.
- Avoid silent register of invalid paths.
