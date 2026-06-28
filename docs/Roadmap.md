# Roadmap

## Phase 0 — Repository Initialization (Current)

- [x] Cargo workspace with modular Rust crates
- [x] Tauri v2 desktop shell
- [x] React 19 frontend with feature-based architecture
- [x] Design token system with light/dark themes
- [x] Zustand stores, TanStack Router, TanStack Query
- [x] IPC command scaffolding
- [x] Structured logging (Rust tracing, frontend logger)
- [x] Linting, formatting, testing, CI/CD
- [x] Documentation and coding standards

## Phase 1 — Core Platform

- [ ] TN3270 terminal connectivity via xterm.js
- [ ] Monaco Editor integration for COBOL/JCL/PL/I
- [ ] Workspace file system and project management
- [ ] Authentication and session management
- [ ] Settings persistence
- [ ] Mainframe connection profiles

## Phase 2 — Analysis Engine

- [ ] COBOL static analysis
- [ ] JCL job flow parsing
- [ ] Dependency graph visualization with React Flow
- [ ] VSAM and DB2 schema discovery
- [ ] CICS transaction mapping

## Phase 3 — AI Capabilities

- [ ] AI-powered code completion
- [ ] Business rule extraction
- [ ] Natural language code search
- [ ] Modernization recommendations
- [ ] Documentation generation

## Phase 4 — Enterprise Features

- [ ] Multi-user collaboration
- [ ] Role-based access control
- [ ] Audit logging and compliance
- [ ] Application updater
- [ ] Enterprise deployment tooling

## Supported Languages

| Language | Phase 0 | Phase 1 | Phase 2 |
|----------|---------|---------|---------|
| COBOL | Shell | Editor | Analysis |
| JCL | Shell | Editor | Analysis |
| CICS | Shell | — | Mapping |
| VSAM | Shell | — | Discovery |
| DB2 | Shell | — | Schema |
| IMS | Shell | — | Schema |
| PL/I | Shell | Editor | Analysis |
| Assembler | — | — | Future |
| REXX | — | — | Future |
