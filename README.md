# RELIQ

> Engineering the Future of Legacy Systems

RELIQ is an AI-native engineering platform and IDE for IBM Mainframe ecosystems. The desktop app indexes local code estates, builds dependency graphs, and overlays Graph RAG investigation on top of a full developer shell with Monaco editing, terminal emulation, and 17 workspaces.

[Try the browser demo](https://legendaryakshat.github.io/Reliq-IDE/) to explore payroll, banking, insurance and retail samples or drag in your own COBOL files or ZIP archive. Pan and zoom the full graph, search for programs, compare caller counts and branch counts in Analytics, inspect source lines and export a Markdown investigation. Files stay in browser memory. Reload to clear the project.

Choose **Batch · Reconciliation** to follow a JCL job into COBOL, inspect a possible dynamic call cycle and trace nested copybooks. Analytics estimates cyclomatic complexity as one plus IF, UNTIL and non-default WHEN clauses per program.

The browser indexes UTF-8 COBOL (.cbl, .cob, .cobol), COPY members (.cpy, .copy) and JCL (.jcl, .job, .proc). Use one program or job per file and unique member names. COPY references link by filename stem without preprocessing REPLACING clauses. EXEC steps link to programs or external procedures. JCL symbols and runtime-dependent targets can remain unresolved. Dynamic calls inferred from simple literal VALUE or MOVE assignments are candidates for review. Select up to 100 sources (5 MiB unpacked, 20 MiB input, up to 5,000 distinct connections) using loose files or standard unencrypted ZIPs.

[![Animated TAXCALC walkthrough showing the dependency graph, a click through to highlighted COBOL source, and the Markdown report export](assets/reliq-taxcalc-walkthrough.gif)](https://legendaryakshat.github.io/Reliq-IDE/)

## Current Capabilities

- **Local estate indexing** — COBOL/JCL static analysis, SQLite cache, dependency property graphs
- **Dependency Explorer** — React Flow graphs with Guide/Expert modes, progressive click-to-expand
- **Editor & flows** — Monaco for COBOL/JCL/PL/I; COBOL and JCL flow visualizations
- **AI Investigation** — Graph RAG chat, entity lookup, execution memory, knowledge base
- **Operations shell** — Job Explorer, Spool Viewer, Terminal, Datasets, Compile wizard, Connections
- **Premium UI** — Graphite dark/light themes (indigo + cyan accents); branded gold splash/login

## Stack

| Layer | Technology |
|-------|------------|
| Desktop | Tauri v2 |
| Frontend | React 19, TypeScript, Vite, TailwindCSS |
| UI | Radix UI, TanStack Query, TanStack Router, Zustand |
| Backend | Rust (Edition 2024), Cargo Workspaces |

## Repository Structure

```
reliq/
├── apps/desktop/          # Tauri desktop application
├── apps/server/           # Licensed analysis server (HTTP)
├── crates/                # Rust workspace crates
├── deploy/                # Docker + Helm for on-prem server
├── packages/              # Shared frontend packages
├── assets/                # Static assets
├── docs/                  # Architecture and standards
├── scripts/               # Development scripts
└── .github/               # CI/CD workflows
```

## Prerequisites

- Node.js 20+
- Rust 1.85+ (Edition 2024)
- Platform dependencies for [Tauri v2](https://v2.tauri.app/start/prerequisites/)

**Windows:** Use the `x86_64-pc-windows-msvc` Rust toolchain with [Visual Studio Build Tools 2022](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (Desktop development with C++ / MSVC v143 + Windows SDK). The GNU/MinGW toolchain is unsupported for Tauri builds on this project.

```powershell
rustup default stable-x86_64-pc-windows-msvc
```

## Getting Started

```bash
# Install dependencies
npm install

# Generate application icons (first run)
pwsh scripts/generate-icons.ps1

# Start development server with Tauri
npm run tauri dev

# Build for production
npm run tauri build
```

## Development Commands

| Command | Description |
|---------|-------------|
| `npm run dev` | Start Vite dev server |
| `npm run build` | Build frontend |
| `npm run lint` | Run ESLint across workspaces |
| `npm run format` | Format with Prettier |
| `npm run test` | Run unit tests |
| `npm run test:e2e` | Run Playwright tests |
| `npm run tauri dev` | Desktop app (full-local analysis) |
| `npm run server:dev` | Licensed analysis server (port 8787) |
| `npm run server:build` | Release-build the server binary |
| `npm run desktop:thin` | Build thin-client Tauri (no in-process analysis) |
| `cargo test --workspace` | Run Rust unit tests |
| `cargo clippy --workspace` | Run Rust linter |

For production deployment (thin client + on-prem server), see [docs/Deployment.md](docs/Deployment.md).

## Application Flow

```
Splash (branded) → Login / Direct Connect → Welcome / Workspace Gate → IDE Shell
```

The splash and login screens use intentional dark/gold branding. The IDE shell uses the graphite theme system. See [Frontend](docs/Frontend.md) for UI conventions.

## Documentation

Start at **[docs/README.md](docs/README.md)** — full index of IDE workspaces, API, shell, and backend docs.

- [Documentation index](docs/README.md)
- [Product audits](docs/audits/README.md) — feature, outcome, PMF (July 2026)
- [Workflows](docs/Workflows.md)
- [API reference](docs/API.md)
- [Workspaces](docs/workspaces/index.md)
- [Architecture](docs/Architecture.md)
- [Deployment (client/server)](docs/Deployment.md)
- [Platform Architecture](docs/PLATFORM_ARCHITECTURE.md)
- [Frontend & UI](docs/Frontend.md)
- [Product Overview](docs/ProductOverview.md)
- [Website & pitch](docs/marketing/RELIQ_WEBSITE_AND_PITCH.md)
- [Contributing](docs/Contributing.md)
- [Coding Standards](docs/CodingStandards.md)
- [Folder Structure](docs/FolderStructure.md)
- [Roadmap](docs/Roadmap.md)

## License

Proprietary — All rights reserved.
