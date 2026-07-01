# RELIQ

> Engineering the Future of Legacy Systems

RELIQ is an AI-native engineering platform for IBM Mainframe ecosystems. Phase 0 establishes the enterprise-grade foundation for long-term development.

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
├── crates/                # Rust workspace crates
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
| `cargo test --workspace` | Run Rust unit tests |
| `cargo clippy --workspace` | Run Rust linter |

## Application Flow

```
Splash Screen → Login → Workspace Selection → IDE Shell
```

All screens are navigable placeholders. Business logic will be implemented in Phase 1.

## Documentation

- [Architecture](docs/Architecture.md)
- [Contributing](docs/Contributing.md)
- [Coding Standards](docs/CodingStandards.md)
- [Folder Structure](docs/FolderStructure.md)
- [Roadmap](docs/Roadmap.md)

## License

Proprietary — All rights reserved.
