# RELIQ: Engineering the Future of Legacy Systems

> **Product positioning (July 2026 audits):** Reliq is an **investigation and change intelligence platform** for legacy enterprise systems — not “another AI IDE for COBOL.” See [docs/audits/](audits/README.md) for feature, outcome, and PMF diligence.

RELIQ is an AI-native engineering platform and modern Integrated Development Environment (IDE) designed specifically for IBM Mainframe ecosystems. By bridging the gap between decades-old legacy technologies and state-of-the-art software engineering practices, RELIQ enables enterprises to maintain, analyze, and modernize mainframe codebases with unprecedented speed and safety.

---

## 1. High-Level Vision & Strategy

Mainframe environments support the core transactional backbones of global banking, insurance, retail, and government systems. However, development on these platforms faces severe challenges:
- **Skills Depletion**: The workforce familiar with COBOL, JCL, Assembler, and PL/I is retiring.
- **Outdated Tooling**: Developers must choose between low-productivity green screen terminal emulators (e.g., TN3270) or heavy, slow, Eclipse-based IDEs (e.g., IBM Developer for z/OS - IDz).
- **Extreme Complexity**: Mainframe systems are highly interconnected, where a single JCL job changes a dataset that affects hundreds of COBOL programs, making impact analysis manual and error-prone.

**RELIQ solves these challenges** by providing an ultra-fast, local-first desktop IDE that parses legacy codebases into a property graph, caches it locally in SQLite, and overlays an AI-native **Graph RAG (Retrieval-Augmented Generation)** assistant. This allows developers to query codebase structures, analyze impact, and modernize legacy components in natural language with absolute precision.

---

## 2. Technical Stack

RELIQ is built as a hybrid desktop application utilizing a modern, secure, and high-performance stack:

```
┌────────────────────────────────────────────────────────┐
│                      DESKTOP SHELL                     │
│                        Tauri v2                        │
└───────────────────────────┬────────────────────────────┘
                            │ (IPC Command Bridge / FFI)
 ┌──────────────────────────┴────────────────────────────┐
 │  FRONTEND UI (web-tech)  │    BACKEND SERVICE (Rust)  │
 │  React 19, TypeScript    │    Cargo Workspaces,       │
 │  Vite, TailwindCSS,      │    SQLite, lib3270 FFI,    │
 │  Zustand, TanStack,      │    Graph RAG Engine,       │
 │  React Flow, Monaco      │    Local Embeddings / LLM  │
 └──────────────────────────┴────────────────────────────┘
```

### Stack Components

| Layer | Technology | Role |
| :--- | :--- | :--- |
| **Desktop Shell** | [Tauri v2](https://v2.tauri.app/) | Secure, lightweight OS wrapper. Replaces Electron with native OS webviews, resulting in a tiny disk footprint (~30MB) and minimal memory usage. |
| **Frontend UI** | React 19, TypeScript, Vite | Modern user interface with high-fidelity components, light/dark themes, and real-time state synchronization. |
| **Backend Core** | Rust (Edition 2024) | High-performance, memory-safe backend orchestrating AST parsers, local SQLite caching, file-system indexing, FFI bindings, and AI orchestration. |
| **Code Editor** | Monaco Editor | Embeds VS Code's core editor with custom syntax highlighting and language server services for COBOL, JCL, and PL/I. |
| **Dependency Graphs**| React Flow | Renders interactive, zoomable, and filterable visual representations of program CALL graphs and JCL step execution flows. |
| **Database/Cache** | SQLite ([rusqlite](https://github.com/rusqlite/rusqlite)) | Local relational store executing high-performance queries for indexed files, dependency tables, layout summaries, and RAG vector embeddings. |

---

## 3. Repository Architecture (Cargo Monorepo)

The RELIQ codebase is organized as a unified monorepo. It contains Rust crates in a Cargo workspace and shared TypeScript packages managed under npm workspaces.

```
reliq/
├── apps/
│   └── desktop/                  # Tauri desktop application
│       ├── src/                  # React 19 frontend application
│       └── src-tauri/            # Tauri desktop configuration and commands
├── crates/                       # Modular Rust backend crates
│   ├── ai/                       # Graph RAG AI assistant & Vector store
│   ├── api/                      # In-process HTTP-like API router
│   ├── auth/                     # Session security & connection profiles
│   ├── cache-db/                 # SQLite storage layer with WAL & memory optimization
│   ├── cobol-engine/             # COBOL parsing, copybook catalog, & AST builder
│   ├── config/                   # Type-safe environment validation
│   ├── core/                     # Shared domain models & custom error types
│   ├── datasets/                 # Mainframe dataset catalog & inventory facade
│   ├── estate-engine/            # Multi-engine parser coordinator & project indexer
│   ├── graph/                    # Code dependency property-graph builder
│   ├── jcl-engine/               # JCL parser, PROC/INCLUDE expander, & AST builder
│   ├── jobs/                     # Background job orchestrator
│   ├── lib3270-ffi/              # Dynamic C bindings to TN3270 protocol
│   ├── logging/                  # Structured JSON tracing subscriber
│   ├── runtime/                  # Script & compiler local runtime executor
│   ├── terminal/                 # Terminal automation facade
│   ├── updater/                  # Delta-based application update manager
│   ├── utils/                    # Common utilities & OS helpers
│   ├── viewer/                   # Code preview & HTML summary generation
│   ├── workspace/                # File-system explorer & index fingerprint manager
│   ├── knowledge/                # Knowledge documents & provenance
│   ├── knowledge-graph/          # Property graph store & traversal
│   ├── entity-resolution/        # Canonical entity resolution
│   ├── document-ingestion/       # Git history & local file ingestion
│   ├── document-processing/      # Chunking & metadata extraction
│   ├── evidence-engine/          # Evidence bundles & explanation
│   ├── retrieval/                # Hybrid lexical + graph + vector retrieval
│   ├── graph-algorithms/         # Cycles, components, reachability
│   ├── planner/                  # Deterministic execution planning
│   ├── agents/                   # Specialist agents & stage executor
│   └── memory/                   # Execution fingerprints & artifact reuse
├── packages/                     # Shareable frontend packages
│   ├── icons/                    # Tailored SVG icon library
│   ├── shared/                   # Global logger & utility variables
│   ├── theme/                    # Design tokens (Tailwind configuration, CSS variables)
│   ├── types/                    # Common TypeScript bindings mapped from Rust types
│   └── ui/                       # Reusable custom Radix UI primitives
└── docs/                         # Architecture, roadmap, & coding guidelines
```

---

## 4. Deep Dive: How RELIQ Works

RELIQ combines static source code analysis, emulation protocols, and semantic intelligence to provide a comprehensive developer tool.

### A. Static Parser & Analysis Engines

Rather than relying on mainframe compilers or heavy host-side servers, RELIQ features high-performance, offline-capable, regex-driven static analysis engines written in Rust.

#### 1. COBOL Engine (`cobol-engine`)
COBOL code contains structured divisions (`IDENTIFICATION`, `ENVIRONMENT`, `DATA`, `PROCEDURE`) that determine its execution and data layout. The RELIQ COBOL engine parses these components to extract:
* **Data Hierarchies**: Evaluates data levels (e.g., `01`, `05`, `10`) in the `WORKING-STORAGE` and `FILE` sections, recording field size, type (`PICTURE` clauses), and parent-child structural nesting.
* **Copybook Dependencies**: Identifies `COPY` statement copybooks, matching them against local copy libraries to build dependency trees.
* **Program Call Hierarchies**: Extracts outbound `CALL` statements to subprograms (both static and dynamic).
* **DB2 SQL Statements**: Scans and parses `EXEC SQL ... END-EXEC` blocks to discover target tables, columns, and operations (`SELECT`, `INSERT`, `UPDATE`, `DELETE`).
* **File Operations**: Parses `FILE-CONTROL` and `SELECT ... ASSIGN TO` declarations to link programs to external physical datasets or DD names.

#### 2. JCL Engine (`jcl-engine`)
JCL (Job Control Language) acts as the workflow orchestrator on IBM Mainframes. RELIQ parses JCL into a strict AST to reconstruct:
* **Steps & Execution Targets**: Identifies what programs (`PGM=...`) or cataloged procedures (`PROC=...`) are executed in each step.
* **Data Definitions (DD Cards)**: Tracks dataset declarations (`DSN=...`), identifying dataset paths, read/write modes, and disposition flags (`DISP=SHR`, `DISP=OLD`, `DISP=MOD`, `DISP=NEW`).
* **Procedure Cataloging & Expansion**: Pre-loads procedure libraries (`PROCLIB`), matches `EXEC PROC` references, and expands cataloged procedures in-place to trace the exact sequence of underlying steps.
* **Symbolic Parameter Substitution**: Resolves symbolic variables and JCL parameters (e.g., `&HLQ.`, `&ENV.`) throughout execution blocks to identify final resolved dataset names.

#### 3. Estate Engine (`estate-engine`)
The `estate-engine` coordinates the individual parsers during project directory scanning. It walks the directory tree, classifies files based on extensions, maintains a hash-based index fingerprint (to scan only modified files), and merges parsed entities into a single unified `EstateSnapshot`.

---

### B. Portable Mainframe Communication: `lib3270-ffi`

To talk to active mainframe instances, IDEs typically require installing terminal emulators, configuring specific Windows drivers, or compiling heavy C libraries. RELIQ achieves a **zero-dependency deployment** on Windows through a customized dynamic FFI (Foreign Function Interface) layer:

1. **Embedded Binary Resource**: The compiled `lib3270.dll` binary (a TN3270 emulator library) is embedded directly into the Rust backend executable at compile time using `include_bytes!`.
2. **Dynamic Extraction & Loading**: On startup, RELIQ extracts the DLL to a temporary directory and loads it dynamically using the `libloading` crate. If a sharing violation occurs (e.g., if the app is restarted), it gracefully recovers and hooks into the existing DLL.
3. **Automated Paths**: To resolve indirect dependencies of lib3270, the crate automatically prepends MSYS2 MinGW64 bin paths to the Windows `PATH` environment variable if available.
4. **Thread-Safe Facade**: Since Tauri commands execute asynchronously across multiple OS threads, `lib3270-ffi` wraps raw C pointers (`*mut c_void`) in a synchronized `AppSession` structure. It uses mutex locks to synchronize terminal operations, keystrokes, and cursor updates, preventing segmentation faults.
5. **Real-Time Polling**: A dedicated screen-polling worker polls the session state and streams differential updates to the React frontend, allowing a smooth TN3270 terminal interface running within the IDE shell.

---

### C. SQLite Cache Database (`cache-db`)

Rather than re-parsing the codebase on every boot or query, RELIQ stores the extracted ASTs and dependency graphs in a highly optimized SQLite database file (`cache.db`) located in the project's local state directory.

#### Schema Overview
* `indexed_files`: Lists all tracked files, sizes, modification timestamps, and extensions.
* `file_analysis`: Caches per-file line counts, engine types, parsing errors, entities, and edges.
* `estate_entities` / `estate_edges`: Stores the global dependency graph. Entities represent programs, tables, copybooks, and datasets. Edges store relations (`CALLS`, `USES_COPYBOOK`, `READS_DSN`, `WRITES_DSN`, `DECLARES_TABLE`).
* `viewer_cache`: Caches pre-computed syntax-highlighted code panels and HTML descriptions for immediate loading in the UI.
* `vector_chunks` / `vector_meta`: Stores semantic vector embeddings for local RAG queries.
* `estate_feedback`: Allows developers to record manual overrides or notes on inferred relationships, creating a closed-loop refinement system.

#### Performance Optimization
The SQLite database executes under extreme hardware-tailored pragmas for near-instant access:
* **WAL Mode (Write-Ahead Logging)**: Enables concurrent reads while a write operation (like indexing) is in progress.
* **Synchronous = NORMAL**: Reduces disk sync frequency while preserving database integrity.
* **Temp Store = MEMORY**: Forces temporary indexes and tables to load in RAM.
* **Memory Mapping (`mmap_size`)**: Enables direct memory mapping of database pages, bypassing standard OS file-read calls.

---

### D. Graph-RAG AI Orchestrator (`ai`)

A major differentiator for RELIQ is its **Graph RAG** engine. Traditional AI coding assistants only search for text similarities (Semantic Vector Search), which fails for mainframe applications because critical context is split across multiple file types (e.g., JCL mapping a dataset to a COBOL program).

RELIQ resolves queries using a multi-mode hybrid retrieval system:

```
                  ┌───────────────────────────────┐
                  │          User Query           │
                  │ "What affects HLQ.PAYROLL?"   │
                  └───────────────┬───────────────┘
                                  ▼
      ┌───────────────────────────┼───────────────────────────┐
      ▼                           ▼                           ▼
┌───────────┐               ┌───────────┐               ┌───────────┐
│  LEXICAL  │               │ SEMANTIC  │               │   GRAPH   │
│ (Ripgrep) │               │  (Vector) │               │ (SQLite)  │
└─────┬─────┘               └─────┬─────┘               └─────┬─────┘
      │                           │                           │
      └───────────────────────────┼───────────────────────────┘
                                  ▼
                    ┌───────────────────────────┐
                    │     Context Assembler     │
                    │   (Merges & De-duplicates)│
                    └─────────────┬─────────────┘
                                  ▼
                    ┌───────────────────────────┐
                    │      LLM Generator        │
                    │   (Forces citations)      │
                    └─────────────┬─────────────┘
                                  ▼
                    ┌───────────────────────────┐
                    │    Sanitized Answer &     │
                    │    Interactive Citations  │
                    └───────────────────────────┘
```

1. **Lexical Indexing**: Performs exact string matches across the codebase for identifiers, variable names, and datasets.
2. **Semantic Vector Store**: Generates vector embeddings of code chunks and metadata, enabling natural language conceptual search.
3. **Graph Retrieval**: Queries SQLite (and optionally Neo4j) to traverse relationships. For instance, if the user queries a database table, the graph retriever fetches not only the table representation but also all COBOL programs referencing it and the JCL jobs that execute those programs.
4. **Context Assembly**: The orchestrator merges hits from all modes, filters duplicates, formats them into a structured prompt, and feeds them to the LLM.
5. **Citation Guardrails**: The LLM prompt enforces strict citation guidelines. The final output maps terms directly to file paths and line ranges in the workspace, rendering clickable links in the IDE chat.

---

## 5. Why RELIQ is Superior to Other Systems

RELIQ represents a paradigm shift in legacy code maintenance. The table below illustrates how it compares against traditional mainframe development workflows:

| Capability | Traditional TN3270 Green Screens | IBM Developer for z/OS (IDz) | RELIQ IDE |
| :--- | :--- | :--- | :--- |
| **System Footprint & Speed** | Extremely lightweight, but limited to a command-line interface. | Heavy Eclipse client, high RAM usage, slow workspace loading, prone to UI freezes. | **Ultra-lightweight Tauri v2 shell.** Native Rust performance. Starts in milliseconds. |
| **Connection Dependency** | Requires constant, low-latency connection to mainframe. | Relies on active host-side server agents (z/OS Explorer) to fetch and search files. | **Local-First.** Code is parsed, indexed, and analyzed locally. Work offline or online. |
| **Dependency Analysis** | Manual search using `SRCHFOR` or ISPF utility 3.4. Highly error-prone. | Basic syntax-based refactoring and workspace search. | **Deterministic Property Graph.** Instantly displays end-to-end program calls, copybook hierarchies, and job flows. |
| **AI Capabilities** | None. | Basic code completion assistants without architectural understanding. | **Mainframe-specific Graph RAG.** Connects JCL workflows, COBOL variables, and DB2 tables in natural language context. |
| **Visual Diagnostics** | Text-based menus. | Heavy, static diagrams that require host compilations to generate. | **Interactive React Flow graphs** dynamically populated from local SQLite cache. |
| **Deployment Model** | Emulator client license management per user. | Complex workstation installation with numerous plugins and host-side agent configuration. | **Single Portable Binary** with embedded native DLLs. Drag, drop, and run. |
| **Knowledge Capture** | Paper documentation or isolated wikis that quickly grow stale. | Shared repositories with manual annotations. | **In-IDE User Feedback Loop.** Assertions and overrides are saved back to the index, enriching the AI model's local context. |

---

## 6. Phase-by-Phase Development Roadmap

RELIQ's implementation is structured into product phases. For the authoritative checklist see [Roadmap.md](Roadmap.md).

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                                   ROADMAP                                   │
├───────────────┬───────────────┬───────────────┬───────────────┬─────────────┤
│    PHASE 0    │    PHASE 1    │    PHASE 2    │    PHASE 3    │   PHASE 4   │
│  Repository   │ Core Platform │ Analysis Eng. │  AI Features  │ Enterprise  │
│  (Completed)  │ (Mostly Done) │ (Mostly Done) │   (Partial)   │  (Planned)  │
└───────────────┴───────────────┴───────────────┴───────────────┴─────────────┘
```

### Phase 0: Repository Initialization (Completed)
* Cargo workspace with 30+ modular Rust crates.
* Tauri v2 desktop shell and React 19 frontend.
* Design tokens for graphite dark/light themes.
* IPC channels, structured logging, CI/CD, and documentation.

### Phase 1: Core Platform (Mostly Done)
* Monaco Editor with COBOL, JCL, and PL/I tokenization.
* TN3270 terminal UI (xterm.js) with backend session path.
* Splash/login flow, connection profiles, workspace management, settings persistence.
* Remaining: production auth backend, live LPAR terminal sessions.

### Phase 2: Analysis Engine (Mostly Done)
* COBOL and JCL static parsers connected to React Flow visualizations.
* Dependency Explorer with progressive expand; COBOL and JCL flow views.
* Entry points workspace.
* Remaining: VSAM/DB2 discovery, CICS transaction mapping.

### Phase 3: AI Capabilities (Partial)
* Graph RAG orchestration and AI Investigation workspace.
* Agents, planner, retrieval, and execution memory pipeline.
* Hybrid codebase search (lexical + graph + vector).
* Remaining: reliable chat streaming, inline completion, business rule extraction at scale.

### Phase 4: Enterprise Features (Planned)
* Multi-user collaboration, RBAC, audit logging, enterprise updater, deployment tooling.

### Deferred: Live Mainframe Integration
* Live jobs, datasets, CICS, and compile-to-host require a mainframe runtime adapter. Documented in the Diagnostics workspace and [TODO/implementation-priority.md](../TODO/implementation-priority.md).
