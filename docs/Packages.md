# npm Packages

Shared frontend packages under `packages/`. Workspace-linked as `@reliq/*`.

## @reliq/types

**Path:** `packages/types`

Shared TypeScript types: environment, diagnostics, service status, theme mode, IPC payloads.

## @reliq/shared

**Path:** `packages/shared`

- `APPLICATION_NAME`, `ROUTES`, `SUPPORTED_LANGUAGES`
- Central `logger` for frontend

## @reliq/theme

**Path:** `packages/theme`

Design tokens: spacing, timing, radius, shadows, typography. Exports `tokens.css` for programmatic access.

IDE primary theme lives in `apps/desktop/src/styles/globals.css` (graphite); `@reliq/theme` supplements shared constants.

## @reliq/ui

**Path:** `packages/ui`

Reusable React primitives: `Button`, `Badge`, `Card`, `cn()` utility. Radix + Tailwind.

Use for lightweight pages (e.g. About). Prefer `apps/desktop/src/design-system/` for IDE workspaces.

## @reliq/icons

**Path:** `packages/icons`

SVG React icons: `ReliqLogo`, terminal, workspace, settings, chevrons.

## Import guidance

```typescript
import { ReliqLogo } from "@reliq/icons";
import { APPLICATION_NAME } from "@reliq/shared";
import { Button } from "@reliq/ui";
import type { ThemeMode } from "@reliq/types";
```

All packages are `private` v0.1.0 ESM, declared in root `package.json` workspaces.

## Related

- [DesignSystem.md](DesignSystem.md)
- [FolderStructure.md](FolderStructure.md)
