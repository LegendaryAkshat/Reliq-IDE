# Frontend & UI

Reference for contributors working on the Reliq desktop UI (`apps/desktop/src`).

## Themes

Two application themes are defined in [`apps/desktop/src/lib/theme.ts`](../apps/desktop/src/lib/theme.ts) and applied via CSS variables in [`apps/desktop/src/styles/globals.css`](../apps/desktop/src/styles/globals.css):

| Theme | Accents | Use |
|-------|---------|-----|
| `graphite-dark` | Indigo `#818cf8`, cyan `#22d3ee` | Default premium IDE look |
| `graphite-light` | Indigo `#6366f1`, cyan `#0891b2` | Light workspace parity |

Toggle themes in **Settings**. Monaco follows the active theme (`vs-dark` / `vs`).

Key token families: `--surface-*`, `--cx-*` (text/muted), `--color-interactive`, `--cx-ai`, `--overlay-*`, `--log-panel-bg`, `--modal-scrim`.

## Design System

Shared components live under `design-system/`:

| Component | Purpose |
|-----------|---------|
| `Card`, `MetricCard`, `AICard` | Elevated content panels |
| `PageHeader` | Workspace titles and actions |
| `StatusChip` | Semantic status badges (prefer over legacy `StatusBadge`) |
| `Button`, `Toolbar`, `EmptyState` | Interactive chrome |
| `ShellPanels` | Right AI panel layout |
| `design-system/graph/` | Dependency graph engine (React Flow) |
| `design-system/cobol-flow/` | COBOL control-flow view |
| `design-system/jcl-flow/` | JCL step-flow view |

Use design tokens and utility classes (`glass-panel`, `bg-log-panel`, `bg-modal-scrim`) instead of hardcoded colors in IDE surfaces.

## Splash Exception

[`features/splash/`](../apps/desktop/src/features/splash/) is **intentionally outside** the graphite token system:

- Dark canvas (`#020203`, `bg-black/*`)
- Gold brand accents (`#c5a059`, `#d4af37`)
- Hardcoded zinc/white muted text on login inputs

This branded loading/login experience is by design and should not be migrated to `--surface-*` tokens unless product explicitly requests it. See [Coding Standards](CodingStandards.md).

Routing: `pages/splash-page.tsx` and `pages/login-page.tsx` both render `SplashScreen` from `features/splash/components/splash-screen.tsx`.

## Workspaces

17 surfaces are reachable from the activity bar and command palette (`Ctrl+K`):

| ID | Label | Group |
|----|-------|-------|
| `dashboard` | Dashboard | — |
| `editor` | Editor | Develop |
| `program` | Program Explorer | Develop |
| `dependency` | Dependency Graph | Develop |
| `search` | Search | Develop |
| `jobs` | Job Explorer | Operations |
| `spool` | Spool Viewer | Operations |
| `terminal` | Terminal | Operations |
| `dataset` | Datasets | Operations |
| `compile` | Compile | Operations |
| `investigation` | AI Investigation | Intelligence |
| `execution-memory` | Execution Memory | Intelligence |
| `entrypoints` | Entry Points | Intelligence |
| `knowledge` | Knowledge Base | Intelligence |
| `connection` | Connections | System |
| `settings` | Settings | System |
| `diagnostics` | Diagnostics | System |

## Dependency Graph UX

- **Guide mode** defaults to **vertical** (dagre layered) layout — not radial.
- **Progressive expand**: nodes with hidden children show a **+N** affordance; click fetches a depth-1 subgraph and merges via `ProgressiveGraphLoader.mergeChunk()` in Dependency Explorer.
- **Collapse** uses `collapsedNodeIds` in the graph store to hide exclusive descendants.
- Radial, force, and other layouts remain available in the graph toolbar.

Program Explorer uses the same graph canvas but does not yet wire progressive expand (deferred).

## API and State

- Backend calls: [`api/client.ts`](../apps/desktop/src/api/client.ts)
  - **full-local:** Tauri `call_codebase_api` → in-process dispatch
  - **remote:** HTTP to licensed server (`api/transport.ts`, Settings → Server)
- Offline cache: [`api/displayCache.ts`](../apps/desktop/src/api/displayCache.ts) → Tauri `display_cache_*`
- UI state: Zustand (`stores/`)
- Cached server data: TanStack Query

## Related Docs

- [Deployment](Deployment.md) — thin client vs server
- [Architecture](Architecture.md) — crate and IPC overview
- [DesignSystem](DesignSystem.md) — components, graph, flows (deep reference)
- [Roadmap](Roadmap.md) — product phase status
- [Coding Standards](CodingStandards.md) — token and splash rules
