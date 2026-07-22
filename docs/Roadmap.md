# Roadmap

Product phases below describe platform capabilities. **UI rollout phases 1–4** (graph readability, premium graphite theme, workspace polish) are complete as of July 2026.

**Product diligence (July 2026):** Feature, outcome, and PMF audits — including what to build next for bank pilots — live in [docs/audits/](audits/README.md). Prefer those over feature checklists when prioritizing.

## Phase 0 — Repository Initialization (Done)

- [x] Cargo workspace with modular Rust crates
- [x] Tauri v2 desktop shell
- [x] React 19 frontend with feature-based architecture
- [x] Design token system with light/dark themes
- [x] Zustand stores, TanStack Router, TanStack Query
- [x] IPC command scaffolding
- [x] Structured logging (Rust tracing, frontend logger)
- [x] Linting, formatting, testing, CI/CD
- [x] Documentation and coding standards

## Phase 1 — Core Platform (Mostly Done)

- [x] TN3270 terminal UI via xterm.js (backend session simulator / lib3270 path)
- [x] Monaco Editor integration for COBOL/JCL/PL/I
- [x] Workspace file system and project management
- [x] Splash/login flow and connection profiles (Sign In + Direct Connect)
- [x] Settings persistence
- [ ] Production-grade authentication (IdP / real auth backend)
- [ ] Live mainframe terminal session against production LPARs

## Phase 2 — Analysis Engine (Mostly Done)

- [x] COBOL static analysis (`cobol-engine`)
- [x] JCL job flow parsing (`jcl-engine`)
- [x] Dependency graph visualization with React Flow
- [x] COBOL and JCL flow views
- [x] Entry points workspace
- [ ] VSAM and DB2 schema discovery (partial / estate-dependent)
- [ ] CICS transaction mapping

## Phase 3 — AI Capabilities (Partial)

- [x] Graph RAG orchestration (`ai`, `retrieval`, `evidence-engine`)
- [x] AI Investigation workspace (chat with citations)
- [x] Agents, planner, and execution memory pipeline
- [x] Natural language codebase search (hybrid lexical + graph + vector)
- [ ] Reliable chat streaming end-to-end
- [ ] AI-powered inline code completion in Monaco
- [ ] Business rule extraction workflows (specialist agents in progress)
- [ ] Modernization recommendation pipelines

## Phase 4 — Enterprise Features (Planned)

- [ ] Multi-user collaboration
- [ ] Role-based access control
- [ ] Audit logging and compliance
- [ ] Application updater (crate scaffolded)
- [ ] Enterprise deployment tooling

## Deferred — Live Mainframe Integration

These surfaces exist in the UI and API router but require a live mainframe connection or runtime adapter. See [TODO/implementation-priority.md](../TODO/implementation-priority.md) (P0).

- Top-level `/jobs` list and live job enrich/spool/rerun
- Live dataset catalog (`datasetsList`, `datasetMembers`, `datasetRead`)
- CICS integration
- `terminal/wait-for` automation hooks
- Compile wizard → real job submit on host

The Diagnostics workspace documents these deferred integrations in-app.

## UI Evolution (Completed — July 2026)

- **Graph readability** — Guide mode defaults to vertical layout; click **+N** progressive expand in Dependency Explorer
- **Premium graphite theme** — Indigo + cyan accents; dark/light parity across shell, dashboard, workspaces, graphs
- **Splash exception** — Branded dark/gold splash/login retained outside the graphite token system (by design)

## Supported Languages

| Language | Editor | Static Analysis | Notes |
|----------|--------|-----------------|-------|
| COBOL | Yes | Yes | Copybooks, CALL graphs, flow view |
| JCL | Yes | Yes | PROC expansion, job flow view |
| PL/I | Yes | Partial | Editor tokenization |
| CICS | — | Planned | Deferred |
| VSAM | — | Partial | Estate-dependent |
| DB2 | — | Partial | SQL extraction in COBOL |
| IMS | — | Planned | — |
| Assembler | — | — | Future |
| REXX | — | — | Future |
