# Reliq Desktop App — API & Implementation TODO

Audit of mocked APIs, missing real backend integrations, and static/hardcoded details that need major updates.

**Last updated:** 2026-07-05

## Official documentation

Primary docs live under **[docs/](../docs/README.md)**:

- [API reference](../docs/API.md) — canonical endpoint list with real/mock status
- [Workspaces](../docs/workspaces/index.md) — one page per IDE workspace
- [Workflows](../docs/Workflows.md) — end-to-end verification flows

This TODO folder is an **implementation audit supplement** (gaps, mocks, priorities). When docs and TODO disagree, prefer `docs/API.md` and workspace pages.

## Recent completions (July 2026)

- **Graph readability** — Guide mode defaults to vertical layout; click **+N** progressive expand in Dependency Explorer
- **Premium graphite UI** — Indigo/cyan theme rollout across shell, dashboard, workspaces, and graphs (UI phases 2–4)
- **Splash/login** — Restored branded dark/gold styling; hardcoded splash colors are intentional (see [docs/Frontend.md](../docs/Frontend.md))
- **Feature linking** — `api.chat` non-streaming fallback and `api.entity` fallback wired in Investigation / NodeInspector
- **Diagnostics** — In-app "Deferred live-mainframe integrations" section documents P0 gaps

## How to read this folder

| File | Contents |
|------|----------|
| [architecture.md](./architecture.md) | Request flow: UI → Tauri → Rust router |
| [implemented-apis.md](./implemented-apis.md) | **Superseded by** [docs/API.md](../docs/API.md) — kept for audit trail |
| [mock-apis.md](./mock-apis.md) | MockRuntime, terminal simulator, mainframe runtime gaps |
| [dead-routes.md](./dead-routes.md) | Router routes not called from the Tauri UI |
| [partial-behavior.md](./partial-behavior.md) | Chat stream, RAG, semantic IR — degraded paths |
| [tauri-ipc-stubs.md](./tauri-ipc-stubs.md) | Placeholder Tauri commands |
| [static-hardcoded.md](./static-hardcoded.md) | Login, sample paths (splash colors are **by design** — see [docs/Splash.md](../docs/Splash.md)) |
| [implementation-priority.md](./implementation-priority.md) | Recommended work order (P0–P3) |
| [python-parity.md](./python-parity.md) | Comparison with `AI_Code_Analyzer` reference |

## Executive summary

- **All `client.ts` endpoints are routed** in `crates/api/src/router.rs` — no missing paths for the IDE client.
- **Gaps are implementation quality**, not routing: mainframe ops (jobs, connections, TN3270, compile/submit) are mock or UI-only.
- **Core analysis is real:** workspace indexing, estate build, graph/search/impact, viewer, knowledge feedback, Neo4j export.
- **Python reference has remote mainframe runtime adapter**; Rust only has `MockRuntime` — highest-impact integration gap.

## Key source files

| Area | Path |
|------|------|
| API router | `crates/api/src/router.rs` |
| Mock runtime | `crates/runtime/src/mock.rs` |
| Terminal simulator | `crates/terminal/src/session.rs` |
| Frontend API client | `apps/desktop/src/api/client.ts` |
| Tauri invoke | `apps/desktop/src-tauri/src/lib.rs` |
| Python runtime adapter reference | `AI_Code_Analyzer/api/runtime_adapter.py` |
