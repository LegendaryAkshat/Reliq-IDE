# Implementation priority

Recommended order for closing gaps identified in this TODO folder.

## P0 — Mainframe integration seam

| Task | Files / notes |
|------|----------------|
| **Mainframe runtime adapter** | New `crates/runtime/src/mainframe.rs`; factory in `lib.rs`; env `RELIQ_USE_MAINFRAME_API`, `RELIQ_MAINFRAME_API_URL` |
| **Replace MockRuntime for connections** | `router.rs` connections + connect routes |
| **Replace mock job enrich/spool/rerun** | `handle_jobs_explorer`, spool, rerun in `router.rs` |
| **Wire Terminal workspace to backend** | `TerminalWorkspace/index.tsx` → `/terminal/screen`, `/terminal/send` |

**Outcome:** Job Explorer, Connection Manager, and Terminal reflect real (or reliq-dev) mainframe state.

---

## P1 — User-facing correctness

| Task | Files / notes |
|------|----------------|
| **Real auth** | `splash-login-panel.tsx` + new auth module or external IdP |
| **Compile wizard → job submit** | `CompileWizard/index.tsx` + `/jobs/submit` or mainframe API |
| **True chat streaming** | `handle_chat_stream` + Tauri events; `client.ts` `chatStream` |
| **Remove PAYRUN042 silent fallback** | `handle_jobs_explorer` — show empty state in UI instead |

---

## P2 — Cleanup & consistency

| Task | Files / notes |
|------|----------------|
| **Resolve top-level `/jobs/*`, `/datasets/*`** | Implement via mainframe API or remove from `router.rs` |
| **Wire or remove `buildSemanticIr`** | `client.ts` + Knowledge Base UI |
| **Configurable sample estate** | `WelcomeScreen.tsx` |
| **Delete dead `workspace-page.tsx`** | Router already uses welcome/workspace gate |
| **Rename `legacy-studio-connections`** | `ConnectionManager/index.tsx` |
| **Consolidate settings stores** | `settings-store` / `settingsStore` |
| **Program Explorer progressive expand** | Wire `onExpandNode` + `ProgressiveGraphLoader.mergeChunk()` same as Dependency Explorer — deferred to Phase 5 |

---

## P3 — Polish

| Task | Files / notes |
|------|----------------|
| **Tauri IPC stubs** | Implement or remove `list_jobs`, `list_terminal_sessions`, etc. |
| **RAG status in Settings** | Index built / missing / building |
| **Graph-only stream when no OpenAI key** | `handle_chat_stream` parity with `handle_chat` |
| **Integration tests vs Python fixtures** | `crates/api/tests/` + CardDemo samples |

---

## Verification checklist (per IronBee / manual)

After each P0 item:

1. Splash mainframe connect → terminal status `connected`.
2. Job Explorer → spool/rerun against mainframe API (or recorded fixtures).
3. Connection Manager → connect updates status from adapter, not static message.
4. Terminal workspace → screen updates on Enter/PF keys via API.

Core analysis (no mainframe API required):

1. Register project → reindex → estate build → dashboard populated.
2. Viewer opens COBOL/JCL with flow graph.
3. Chat returns graph-aware answer without API key.
