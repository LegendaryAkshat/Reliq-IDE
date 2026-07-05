# Design System

Deep reference for UI components and graph subsystems. Short overview: [Frontend.md](Frontend.md).

## Theme tokens

**File:** `apps/desktop/src/styles/globals.css`

| Family | Examples |
|--------|----------|
| Surfaces | `--surface-canvas`, `--surface-panel`, `--surface-card` |
| Text | `--cx-text`, `--cx-muted`, `--primary-on` |
| Interactive | `--color-interactive`, `--cx-ai` |
| Overlays | `--overlay-subtle`, `--overlay-scrim`, `--modal-scrim`, `--log-panel-bg` |
| Graph | `--graph-edge-perform`, `--graph-accent-*`, `--hero-gradient` |
| Elevation | `shadow-elevation-*`, `glass-panel` |

Themes: `graphite-dark`, `graphite-light` — see [Configuration.md](Configuration.md).

## Core components (`design-system/`)

| Component | File | Use |
|-----------|------|-----|
| `Card` | `Card.tsx` | Base elevated panel |
| `MetricCard` | `MetricCard.tsx` | KPI strip |
| `AICard` | `AICard.tsx` | AI-accent panels |
| `PageHeader` | `PageHeader.tsx` | Workspace titles |
| `StatusChip` | `StatusChip.tsx` | Semantic badges (prefer over `StatusBadge`) |
| `Button` | `Button.tsx` | Variants: default, ghost, ai |
| `Toolbar` | `Toolbar.tsx` | Glass toolbar + gradient line |
| `EmptyState` | `EmptyState.tsx` | Zero-state hero |
| `ShellPanels` | `ShellPanels.tsx` | 3-pane workspace layout |
| `ProgramBriefPanel` | `ProgramBriefPanel.tsx` | Graph side summary |

## Graph engine (`design-system/graph/`)

| Area | Purpose |
|------|---------|
| `GraphCanvasView` | React Flow host |
| `GraphEngine` | Layout, camera, interactions |
| `DependencyNode` | Estate node rendering, +N expand |
| `ProgressiveGraphLoader` | `mergeChunk()` for expand |
| Layouts | `dagreLayout`, `radialLayout`, `elkLayout`, `layoutPipeline` |
| `graphStore` | Guide/Expert, depth, collapsed IDs |
| `NodeInspector` | Selected node detail + `entity` fallback |
| `useGraphExport` | PNG/SVG export |

Guide mode: vertical default, clustering threshold ~40, depth dimming.

## COBOL flow (`design-system/cobol-flow/`)

Control-flow visualization for COBOL programs: `CobolFlowEngine`, `CobolFlowView`, paragraph nodes, copy/res edges. Theme: `cobolFlowTheme.ts`.

## JCL flow (`design-system/jcl-flow/`)

JCL step flow: `JclFlowEngine`, `JclFlowNode`, `jclGraphTransform`. Theme: `jclFlowTheme.ts`.

## Splash exception

`features/splash/` uses hardcoded gold/dark styling — **not** graphite tokens. See [Splash.md](Splash.md).

## `@reliq/ui` vs `design-system/`

| Package | When to use |
|---------|-------------|
| `@reliq/ui` | Shared primitives in `packages/ui` (Button, Badge, Card, `cn`) — about page, early shells |
| `design-system/` | IDE-specific premium components, graph, flows |

New IDE features should prefer `design-system/` and tokens in `globals.css`.

## Related

- [Packages.md](Packages.md) — `@reliq/theme`
- [CodingStandards.md](CodingStandards.md)
