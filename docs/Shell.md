# IDE Shell

Chrome shared across all workspaces at route `/workspace`.

## Layout

```
┌─────────────────────────────────────────────────────────┐
│ TitleBar (Tauri — hidden on splash route)               │
├────┬────────────────────────────────────────────────────┤
│    │                                                    │
│ A  │              ActiveWorkspace                       │
│ c  │         (one of 17 workspace modules)              │
│ t  │                                                    │
│ i  ├────────────────────────────────────────────────────┤
│ v  │ StatusBar                                          │
│ i  │                                                    │
│ t  │                                                    │
│ y  │                                                    │
│    │                                                    │
└────┴────────────────────────────────────────────────────┘
     CommandPalette (modal overlay, Ctrl+K)
```

## AppShell

**File:** `shell/AppShell.tsx`

Composes:

- `CommandPalette`
- `ActivityBar` (left rail)
- `ActiveWorkspace` from `workspaces/index.tsx`
- `StatusBar`

Hooks: estate build poll (`useEstateBuildPoll`), RAG ensure (`useProjectRagEnsure`).

## ActivityBar

**File:** `shell/ActivityBar.tsx`

Groups: Overview, Develop, Operations, Intelligence, System. Sets `activeWorkspace` in store.

## TitleBar

**File:** `components/TitleBar.tsx`

Tauri window drag region, minimize/maximize/close, product brand. Mounted from router root when not on `/`.

## CommandPalette

**File:** `components/CommandPalette.tsx`

- Shortcut: `Ctrl+K` / `Cmd+K` (registered on workspace gate page)
- Workspace navigation (all 17 IDs)
- File search from project `tree` API

## StatusBar

**File:** `components/StatusBar.tsx` (re-export `shell/StatusBar.tsx`)

Shows project path, backend health, estate build status, RAG status, memory status. Actions: reindex, estate rebuild.

**API:** `workspace`, `estateStatus`, `reindex`, `estateBuild`, `ragStatus`, `memoryStatus`

## Layout primitives

| Component | File | Use |
|-----------|------|-----|
| `ShellPanels` | `design-system/ShellPanels.tsx` | 3-pane resizable workspace layout |
| `BottomPanelTabs` | `shell/BottomPanel.tsx` | Tabbed bottom panel chrome |

~~`SidePanels`~~ — deleted (duplicate investigation surfaces; see [audits](audits/README.md)).

## Shared dialogs & pickers

| Component | File |
|-----------|------|
| `MainframeConnectionDialog` | `components/MainframeConnectionDialog.tsx` |
| `ChangeProgramDialog` | `components/ChangeProgramDialog.tsx` |
| `ProgramNavigator` | `components/ProgramNavigator.tsx` |
| `ProgramBriefPanel` | `design-system/ProgramBriefPanel.tsx` |
| `NodeInspector` | `design-system/graph/components/NodeInspector.tsx` |
| `AiSettingsPanel` | `components/AiSettingsPanel.tsx` |

## ToastHost

**File:** `components/ToastHost.tsx` — mounted on `workspace-gate-page.tsx` for global toasts.

## Workspace store

**File:** `stores/workspace-store.ts` (import as `@/stores/workspaceStore`)

| State | Purpose |
|-------|---------|
| `projectId`, `projectPath` | Active registered project |
| `activeWorkspace` | Current workspace ID |
| `editorTabs`, `activeTabId` | Editor open files |
| `selectedJobId` | Spool viewer context |
| `graphCenter`, `graphDepth` | Dependency graph focus |
| `mainframeConnection` | TN3270/FTP connection config |
| `commandPaletteOpen` | Palette visibility |
| `bottomPanel` | Editor bottom panel mode |
| `estateBuildInProgress` | Build UI flags |

Business logic stays in Rust API handlers; store holds UI and navigation state.

## Related

- [workspaces/index.md](workspaces/index.md)
- [Routes](Routes.md)
- [API](API.md)
