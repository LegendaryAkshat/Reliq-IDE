# Folder Structure

```
reliq/
├── apps/
│   ├── desktop/                    # Tauri desktop application
│   │   ├── src/                    # React frontend
│   │   │   ├── api/                # client.ts, transport.ts, displayCache.ts
│   │   │   ├── app/                # Application-level tests
│   │   │   ├── application/        # Dashboard, welcome screen
│   │   │   ├── components/         # Shared shell components (palette, status bar)
│   │   │   ├── design-system/      # Cards, graph, COBOL/JCL flows
│   │   │   │   ├── graph/          # React Flow engine, layouts, nodes
│   │   │   │   ├── cobol-flow/     # COBOL control-flow visualization
│   │   │   │   └── jcl-flow/       # JCL step-flow visualization
│   │   │   ├── features/           # Feature modules
│   │   │   │   └── splash/         # Branded splash + login
│   │   │   ├── hooks/              # Shared React hooks
│   │   │   ├── layouts/            # Page layouts
│   │   │   ├── lib/                # Theme, toast, utilities
│   │   │   ├── pages/              # Route pages (splash, login, IDE)
│   │   │   ├── providers/          # React context providers
│   │   │   ├── routes/             # TanStack Router configuration
│   │   │   ├── services/           # IPC helpers
│   │   │   ├── shell/              # Activity bar, bottom panels
│   │   │   ├── stores/             # Zustand state stores
│   │   │   ├── styles/             # globals.css theme tokens
│   │   │   └── workspaces/         # IDE workspace modules (16 + index)
│   │   ├── src-tauri/              # Rust backend (full-local or thin-client)
│   │   │   └── src/commands/       # IPC: terminal, display_cache, diagnostics, …
│   │   └── tests/e2e/              # Playwright tests
│   └── server/                     # Licensed analysis server (Axum HTTP)
│
├── deploy/
│   ├── docker/                     # Dockerfile + docker-compose
│   └── helm/reliq-server/          # Kubernetes Helm chart
│
├── crates/                         # Rust workspace crates
│   ├── agents/                     # Specialist agents, stage executor
│   ├── ai/                         # Graph RAG, LLM providers
│   ├── api/                        # In-process API router
│   ├── auth/                       # JWT + license validation
│   ├── display-cache/              # Client offline snapshot store
│   ├── cache-db/                   # SQLite cache store
│   ├── cobol-engine/               # COBOL static analysis
│   ├── config/                     # Configuration
│   ├── core/                       # Core domain types
│   ├── datasets/                   # Dataset management
│   ├── document-ingestion/         # Document ingestion adapters
│   ├── document-processing/        # Chunking and metadata
│   ├── entity-resolution/          # Entity canonicalization
│   ├── estate-engine/              # Estate indexer coordinator
│   ├── evidence-engine/            # Evidence and explanation
│   ├── graph/                      # Dependency graph facade
│   ├── graph-algorithms/           # Graph algorithms (cycles, SCC)
│   ├── jcl-engine/                 # JCL static analysis
│   ├── jobs/                       # Job orchestration
│   ├── knowledge/                  # Knowledge documents
│   ├── knowledge-graph/            # Property graph store
│   ├── lib3270-ffi/                # TN3270 FFI bindings
│   ├── logging/                    # Structured logging
│   ├── memory/                     # Execution memory and reuse
│   ├── planner/                    # Execution planning
│   ├── retrieval/                  # Hybrid retrieval orchestrator
│   ├── runtime/                    # Runtime executor (mock/mainframe)
│   ├── terminal/                   # Terminal automation
│   ├── updater/                    # Application updates
│   ├── utils/                      # Shared utilities
│   ├── viewer/                     # Code viewer and HTML output
│   └── workspace/                  # Workspace management
│
├── packages/                       # Shared frontend packages
│   ├── icons/                      # Icon components
│   ├── shared/                     # Constants and logger
│   ├── theme/                      # Design tokens
│   ├── types/                      # TypeScript types
│   └── ui/                         # UI component library
│
├── assets/                         # Static assets
├── docs/                           # Documentation
│   ├── audits/                     # Feature / outcome / PMF product audits
│   ├── marketing/                  # Website & pitch brief
│   └── adr/                        # Architecture decision records
├── scripts/                        # Development scripts
├── TODO/                           # API/integration audit notes
└── .github/workflows/              # CI/CD (ci.yml)
```

## Workspaces

Each workspace is a top-level module under `workspaces/` registered in `workspaces/index.tsx` and reachable from `shell/ActivityBar.tsx`:

| Group | Workspaces |
|-------|------------|
| — | Dashboard |
| Develop | Editor, Program Explorer, Dependency Graph, Search |
| Operations | Job Explorer, Spool Viewer, Terminal, Datasets, Compile |
| Intelligence | AI Investigation, Impact, Execution Memory, Entry Points, Knowledge Base |
| System | Connections, Settings, Diagnostics |

## Rust Crate Structure

Each crate follows a consistent internal layout:

```
crates/<name>/
├── Cargo.toml
└── src/
    ├── lib.rs          # Public API
    ├── error.rs        # Error enum (when applicable)
    └── ...             # Domain modules
```
