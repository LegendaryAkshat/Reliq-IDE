# Reliq Documentation

> **Last updated:** 2026-07-22  
> Master index for the Reliq IDE and Cargo monorepo. For gap tracking and mock APIs, see [TODO/](../TODO/) (audit supplement).

## Getting started

- [Project README](../README.md) — prerequisites, dev commands, quick capabilities
- [Roadmap](Roadmap.md) — product phase status and deferred mainframe work
- [Workflows](Workflows.md) — end-to-end user flows
- **[Product audits](audits/README.md)** — feature, outcome, and PMF diligence (July 2026)

## User journey

| Step | Doc |
|------|-----|
| Splash & login | [Splash](Splash.md) |
| Open / register project | [Welcome](Welcome.md) |
| Route reference | [Routes](Routes.md) |
| IDE chrome | [Shell](Shell.md) |

```
Splash → Login / Direct Connect → Welcome → /workspace (IDE shell)
```

## Workspaces

All workspaces are switched from the activity bar or `Ctrl+K` without URL changes. See [workspaces/index.md](workspaces/index.md).

| Group | Workspaces |
|-------|------------|
| Overview | [Dashboard](workspaces/dashboard.md) |
| Develop | [Editor](workspaces/editor.md), [Program Explorer](workspaces/program-explorer.md), [Dependency Graph](workspaces/dependency-graph.md), [Search](workspaces/search.md) |
| Operations | [Jobs](workspaces/jobs.md), [Spool](workspaces/spool.md), [Terminal](workspaces/terminal.md), [Datasets](workspaces/datasets.md), [Compile](workspaces/compile.md) (hidden — trust) |
| Intelligence | [Investigation](workspaces/investigation.md), [Impact](workspaces/impact.md), [Execution Memory](workspaces/execution-memory.md), [Entry Points](workspaces/entry-points.md), [Knowledge Base](workspaces/knowledge-base.md) |
| System | [Connections](workspaces/connections.md), [Settings](workspaces/settings.md), [Diagnostics](workspaces/diagnostics.md) |

## Developer reference

| Topic | Doc |
|-------|-----|
| Architecture overview | [Architecture](Architecture.md) |
| **Client / server deployment** | **[Deployment](Deployment.md)** |
| Folder layout | [FolderStructure](FolderStructure.md) |
| Frontend overview | [Frontend](Frontend.md) |
| Design system (deep) | [DesignSystem](DesignSystem.md) |
| HTTP API (canonical) | [API](API.md) |
| Tauri IPC | [IPC](IPC.md) |
| Rust crates | [Backend](Backend.md) |
| Env & settings | [Configuration](Configuration.md) |
| npm packages | [Packages](Packages.md) |
| Testing & CI | [Testing](Testing.md) |
| Coding standards | [CodingStandards](CodingStandards.md) |
| Contributing | [Contributing](Contributing.md) |

## Platform depth

| Doc | Audience |
|-----|----------|
| [ProductOverview](ProductOverview.md) | Product vision, stack, COBOL/JCL deep dive |
| [PLATFORM_ARCHITECTURE](PLATFORM_ARCHITECTURE.md) | Planner, agents, retrieval pipeline |
| [ApplicationUnderstandingPlatform](ApplicationUnderstandingPlatform.md) | Long-range blueprint (see banner for current vs planned) |
| **[audits/README.md](audits/README.md)** | **Feature / outcome / PMF product audits** |
| [adr/README.md](adr/README.md) | Architecture decision records |
| [marketing/RELIQ_WEBSITE_AND_PITCH](marketing/RELIQ_WEBSITE_AND_PITCH.md) | Website & investor pitch brief |

## Implementation audit

The [TODO/](../TODO/) folder tracks **mock vs real** behavior, dead routes, and priority backlog. Official reference: [API.md](API.md) and workspace docs. TODO is updated when gaps close.

For **product-market and customer-outcome** diligence (not mock-API tracking), see **[docs/audits/](audits/README.md)**.
