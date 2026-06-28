# Folder Structure

```
reliq/
├── apps/
│   └── desktop/                    # Tauri desktop application
│       ├── src/                    # React frontend
│       │   ├── app/                # Application-level tests
│       │   ├── features/           # Feature modules
│       │   ├── layouts/            # Page layouts
│       │   ├── pages/              # Route pages
│       │   ├── providers/          # React context providers
│       │   ├── routes/             # TanStack Router configuration
│       │   ├── services/           # IPC and API services
│       │   ├── stores/             # Zustand state stores
│       │   └── styles/             # Global styles
│       ├── src-tauri/              # Rust backend
│       │   └── src/commands/       # IPC command modules
│       └── tests/e2e/              # Playwright tests
│
├── crates/                         # Rust workspace crates
│   ├── ai/                         # AI orchestration
│   ├── auth/                       # Authentication
│   ├── config/                     # Configuration
│   ├── core/                       # Core domain types
│   ├── datasets/                   # Dataset management
│   ├── graph/                      # Dependency graphs
│   ├── jobs/                       # Job orchestration
│   ├── logging/                    # Structured logging
│   ├── terminal/                   # Terminal automation
│   ├── updater/                    # Application updates
│   ├── utils/                      # Shared utilities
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
├── scripts/                        # Development scripts
└── .github/workflows/              # CI/CD pipelines
```

## Frontend Feature Structure

Each feature owns its components:

```
features/
├── editor/
│   └── components/
├── explorer/
│   └── components/
└── terminal/
    └── components/
```

## Rust Crate Structure

Each crate follows the same internal layout:

```
crates/<name>/
├── Cargo.toml
└── src/
    ├── lib.rs          # Public API
    ├── error.rs        # Error enum
    └── service.rs      # Service facade
```
