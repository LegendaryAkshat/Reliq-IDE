> **Note (2026-07-22):** This document is a **long-range architecture blueprint**. For the **current shipping IDE** (workspaces, API status, routes, mock vs real), start at [README.md](README.md). For **product-market and customer-outcome diligence**, see [audits/README.md](audits/README.md) (change intelligence positioning).

    # RELIQ — Application Understanding Platform
    # Complete System Architecture Document

    > **Classification**: Internal Engineering — Confidential
    > **Version**: 1.0
    > **Status**: Architecture Blueprint
    > **Product Positioning**: RELIQ is not an IDE with AI. It is an Investigation Workspace and **change intelligence platform** for understanding and safely changing enterprise applications.

    ---

    ## Table of Contents

    1. [Executive Summary](#1-executive-summary)
    2. [Core Philosophy](#2-core-philosophy)
    3. [System Architecture](#3-system-architecture)
    4. [Layered Architecture](#4-layered-architecture)
    5. [AI Architecture — Hierarchical Reasoning Engine](#5-ai-architecture--hierarchical-reasoning-engine)
    6. [Knowledge Graph Schema](#6-knowledge-graph-schema)
    7. [Knowledge Schema — Document & Evidence Model](#7-knowledge-schema--document--evidence-model)
    8. [Business Rule Extraction Pipeline](#8-business-rule-extraction-pipeline)
    9. [Requirement → Code Mapping Pipeline](#9-requirement--code-mapping-pipeline)
    10. [Change Simulation Engine](#10-change-simulation-engine)
    11. [Confidence Engine](#11-confidence-engine)
    12. [Evidence Engine](#12-evidence-engine)
    13. [Retrieval Strategy — Hybrid Graph RAG](#13-retrieval-strategy--hybrid-graph-rag)
    14. [UI/UX — Investigation Workspace](#14-uiux--investigation-workspace)
    15. [Database Schema](#15-database-schema)
    16. [API Contracts](#16-api-contracts)
    17. [LLM Prompts](#17-llm-prompts)
    18. [RAG Architecture](#18-rag-architecture)
    19. [Multi-Agent Workflow](#19-multi-agent-workflow)
    20. [Event Pipeline — Incremental Indexing](#20-event-pipeline--incremental-indexing)
    21. [Caching Strategy](#21-caching-strategy)
    22. [Enterprise Roadmap](#22-enterprise-roadmap)
    23. [Core Domain Model Layer](#23-core-domain-model-layer)
    24. [Entity Resolution Layer](#24-entity-resolution-layer)
    25. [Knowledge Versioning & Event Sourcing](#25-knowledge-versioning--event-sourcing)
    26. [Provenance & Metadata Engine](#26-provenance--metadata-engine)
    27. [Separation of Retrieval & Reasoning](#27-separation-of-retrieval--reasoning)
    28. [Planner Memory & Observation Layer](#28-planner-memory--observation-layer)
    29. [Capability Registry & Plugin SDK](#29-capability-registry--plugin-sdk)
    30. [Investigation Templates & Enterprise Governance](#30-investigation-templates--enterprise-governance)

    ---

    ## 1. Executive Summary

    RELIQ is an AI-powered Application Understanding Platform purpose-built for IBM Mainframe ecosystems. It is designed to answer the question enterprise COBOL developers ask most:

    > "How does this application work, and why does it exist?"

    Based on interviews with dozens of experienced COBOL developers, the core insight driving RELIQ is:

    > **Developers spend far more time understanding existing systems than writing new code.**

    Therefore, RELIQ optimizes for **understanding**, not code generation. Every architectural decision in this document flows from that principle.

    ### Key Design Decisions (Resolved)

    | Decision | Resolution |
    | :--- | :--- |
    | **Deployment Model** | Desktop-first + optional enterprise server; **thin client + licensed `apps/server`** for IP protection (see [Deployment.md](Deployment.md)) |
    | **LLM Provider** | OpenAI by default (abstracted LLM provider layer) |
    | **Graph Storage** | SQLite (local) + PostgreSQL (enterprise) with storage-agnostic graph abstraction |
    | **Business Rule Extraction** | Hybrid AST-first + LLM enrichment |
    | **Document Ingestion** | Pluggable adapters (desktop: local files + Git) + API/webhook (enterprise) |
    | **Agent Architecture** | Hierarchical Reasoning Engine (Pipeline + Router + Planner + Modular Specialist Agents) |
    | **UI Paradigm** | Investigation Workspace primary, seamless IDE integration |
    | **Indexing Model** | Full bootstrap + event-driven incremental with dependency-aware scheduling |
    | **Implementation Strategy** | Evolutionary — preserve the engine, redesign the cockpit |

    ---

    ## 2. Core Philosophy

    ### Mission

    RELIQ exists to reduce the time required to understand enterprise applications while increasing confidence in software changes.

    Understanding precedes modification.

    Evidence precedes reasoning.

    Reasoning precedes implementation.

    ### The 5 Rules of RELIQ

    1. **Never optimize for code generation. Optimize for understanding.**
    2. **The AI should think like the best senior developer on the team.**
    3. **Answer WHY before HOW.**
    4. **Every AI answer must include evidence. Never answer "I think."**
    5. **Never hide uncertainty. Display confidence scores.**

    ### What RELIQ Is NOT

    - NOT an AI coding assistant (not Copilot, not Cursor)
    - NOT a code generation tool
    - NOT a syntax highlighter with chat
    - NOT an Eclipse plugin

    ### What RELIQ IS

    - An Investigation Workspace for application understanding
    - A reasoning platform that explains unfamiliar enterprise applications
    - A knowledge graph that connects code, documents, tickets, history, and human knowledge
    - An evidence-based system where every claim is traceable

    ---

    ## 3. System Architecture

    ### High-Level Deployment

    ```
    ┌──────────────────────────────────────────────────────────────────┐
    │                     RELIQ Desktop Application                     │
    │                          (Tauri v2)                                │
    ├──────────────────────────────────────────────────────────────────┤
    │                                                                    │
    │  ┌────────────────────────┐    ┌─────────────────────────────┐   │
    │  │   Investigation UI     │    │        IDE Shell             │   │
    │  │   React 19 / TypeScript│    │   Monaco / Terminal / Git    │   │
    │  │   TanStack / Zustand   │    │   React Flow / xterm.js     │   │
    │  └───────────┬────────────┘    └──────────────┬──────────────┘   │
    │              │          IPC Command Bridge     │                   │
    │  ┌───────────┴─────────────────────────────────┴──────────────┐  │
    │  │                   Rust Backend Engine                        │  │
    │  │                                                              │  │
    │  │  ┌────────────┐  ┌────────────┐  ┌──────────────────────┐  │  │
    │  │  │  Analysis   │  │ Knowledge  │  │   Reasoning          │  │  │
    │  │  │  COBOL/JCL  │  │ Documents  │  │   Planner + Agents   │  │  │
    │  │  │  Parsers    │  │ Tickets    │  │   Graph RAG          │  │  │
    │  │  │  Graph      │  │ Rules      │  │   Business Intent    │  │  │
    │  │  └──────┬─────┘  └──────┬─────┘  └──────────┬───────────┘  │  │
    │  │         └────────────────┼───────────────────┘               │  │
    │  │                          ▼                                    │  │
    │  │              ┌───────────────────────┐                       │  │
    │  │              │   SQLite (cache.db)   │                       │  │
    │  │              │   Entities / Edges    │                       │  │
    │  │              │   Vectors / Rules     │                       │  │
    │  │              │   Documents / Cache   │                       │  │
    │  │              └───────────────────────┘                       │  │
    │  └──────────────────────────────────────────────────────────────┘  │
    └──────────────────────────────────────────────────────────────────┘
                                │
                        (Optional Sync)
                                ▼
    ┌──────────────────────────────────────────────────────────────────┐
    │                   RELIQ Enterprise Server                         │
    │                                                                    │
    │  ┌──────────────┐  ┌──────────────┐  ┌────────────────────────┐  │
    │  │  REST API     │  │  Ingestion   │  │   Shared Knowledge     │  │
    │  │  (Axum)       │  │  Gateway     │  │   Graph                │  │
    │  │               │  │  Adapters    │  │   (PostgreSQL)         │  │
    │  └──────────────┘  └──────────────┘  └────────────────────────┘  │
    │                                                                    │
    │  ┌──────────────┐  ┌──────────────┐  ┌────────────────────────┐  │
    │  │  Background   │  │  Webhook     │  │   Team Sync            │  │
    │  │  Workers      │  │  Receiver    │  │   Annotations          │  │
    │  └──────────────┘  └──────────────┘  └────────────────────────┘  │
    └──────────────────────────────────────────────────────────────────┘
    ```

    ### Technology Stack

    | Layer | Technology | Purpose |
    | :--- | :--- | :--- |
    | Desktop Shell | Tauri v2 | Lightweight native wrapper (~30MB) |
    | Frontend | React 19, TypeScript, Vite | Investigation Workspace UI |
    | UI Components | Radix UI, TanStack Router/Query | Navigation, data fetching |
    | State | Zustand | Client-side state management |
    | Graphs | React Flow | Interactive dependency visualizations |
    | Editor | Monaco Editor | COBOL/JCL/PL/I source viewing |
    | Backend | Rust (Edition 2024) | High-performance analysis engine |
    | Local DB | SQLite (rusqlite, WAL mode) | Entities, edges, vectors, cache |
    | Enterprise DB | PostgreSQL | Shared knowledge graph, team sync |
    | LLM | OpenAI API (GPT-4o / o3) | Business intent, narratives, reasoning |
    | TN3270 | lib3270 (embedded DLL via FFI) | Mainframe terminal connectivity |

    ---

    ## 4. Layered Architecture

    RELIQ is organized into six architectural layers. Each layer depends only on the layers below it. AI never penetrates into the parser layer.

    ```
    ┌─────────────────────────────────────────────────────────┐
    │  LAYER 6 — IDE                                           │
    │  Editor, Terminal, Debugger, Git, File Explorer           │
    │  (Available when developers transition to coding)        │
    ├─────────────────────────────────────────────────────────┤
    │  LAYER 5 — Investigation Workspace                       │
    │  Investigation notebooks, evidence cards, saved queries  │
    │  Business flow diagrams, shareable investigation assets  │
    ├─────────────────────────────────────────────────────────┤
    │  LAYER 4 — Reasoning                                     │
    │  Planner, Specialist Agents, Graph RAG, Change Simulator │
    │  Business Intent Reconstruction, Evidence Validation     │
    ├─────────────────────────────────────────────────────────┤
    │  LAYER 3 — Knowledge                                     │
    │  Documents, Requirements, Tickets, Business Rules        │
    │  SME Annotations, Historical Changes, Tribal Knowledge   │
    ├─────────────────────────────────────────────────────────┤
    │  LAYER 2 — Analysis                                      │
    │  COBOL Parser, JCL Parser, Estate Engine, Graph Builder  │
    │  AST, CFG, DFG, Dependency Extraction, Impact Analysis   │
    ├─────────────────────────────────────────────────────────┤
    │  LAYER 1 — Infrastructure                                │
    │  SQLite/PostgreSQL, File System, Workspace Manager       │
    │  API Router, Configuration, Logging, TN3270 FFI          │
    └─────────────────────────────────────────────────────────┘
    ```

    ### Crate Organization (Evolutionary from Current)

    ```
    crates/
    ├── core/                    # [EXISTING] Domain types, Result, PlatformVersion
    ├── config/                  # [EXISTING] Type-safe environment config
    ├── logging/                 # [EXISTING] Structured tracing
    ├── utils/                   # [EXISTING] Shared utilities
    ├── cache-db/                # [EXISTING] SQLite storage layer
    ├── workspace/               # [EXISTING] File indexing, estate snapshot, queries
    ├── terminal/                # [EXISTING] Terminal automation
    ├── lib3270-ffi/             # [EXISTING] TN3270 dynamic FFI
    ├── runtime/                 # [EXISTING] Script executor
    ├── updater/                 # [EXISTING] App update manager
    ├── api/                     # [EXISTING] In-process API router
    │
    ├── cobol-engine/            # [EXISTING] COBOL parser, AST, copybook catalog
    ├── jcl-engine/              # [EXISTING] JCL parser, PROC expander
    ├── estate-engine/           # [EXISTING] Multi-engine coordinator
    ├── graph/                   # [EXISTING] Search, scoring, impact, semantic IR
    ├── viewer/                  # [EXISTING] Code preview, HTML summaries
    ├── datasets/                # [EXISTING] Dataset catalog
    ├── jobs/                    # [EXISTING] Background job orchestrator
    ├── auth/                    # [EXISTING] Authentication
    ├── ai/                      # [EXISTING → EVOLVE] Graph RAG orchestrator
    │
    ├── knowledge/               # [NEW] Knowledge model, DocumentChunk, SourceType
    ├── document-ingestion/      # [NEW] Pluggable adapters (Git, Jira, Confluence, files)
    ├── business-rules/          # [NEW] AST extraction + LLM enrichment pipeline
    ├── planner/                 # [NEW] Query decomposition into task graphs
    ├── agents/                  # [NEW] Modular specialist reasoning agents
    ├── confidence-engine/       # [NEW] Evidence-weighted confidence scoring
    ├── evidence-engine/         # [NEW] Evidence chain builder and validator
    ├── investigations/          # [NEW] Investigation model, persistence, sharing
    ├── requirements/            # [NEW] Requirement → code mapping
    ├── history/                 # [NEW] Git history, tickets, incident correlation
    ├── change-simulation/       # [NEW] Predictive change impact and risk scoring
    ├── business-process/        # [NEW] End-to-end workflow reconstruction
    ├── enterprise-sync/         # [NEW] PostgreSQL sync, team knowledge sharing
    └── event-bus/               # [NEW] Change event queue, incremental scheduling
    ```

    ---

    ## 5. AI Architecture — Hierarchical Reasoning Engine

    ### Overview

    RELIQ uses a **6-layer Hierarchical Reasoning Engine** that decomposes complex application understanding questions into task graphs, dispatches them to specialist agents, validates evidence, scores confidence, and composes a unified answer.

    ```
    User Query
        │
        ▼
    ┌─────────────────────────┐
    │  Layer 0: Deterministic │    No AI. Parsing, indexing,
    │  Pipeline               │    AST, CFG, DFG, graph,
    │                         │    embeddings, chunking.
    └───────────┬─────────────┘
                ▼
    ┌─────────────────────────┐
    │  Layer 1: Intent        │    Rule-based + lightweight
    │  Classifier             │    classification. Fast.
    └───────────┬─────────────┘
                ▼
    ┌─────────────────────────┐
    │  Layer 2: Planner       │    Decomposes query into
    │                         │    a DAG of sub-tasks.
    └───────────┬─────────────┘
                ▼
    ┌─────────────────────────┐
    │  Layer 3: Specialist    │    Modular set of agents
    │  Agents                 │    with tailored prompts
    │                         │    and retrieval strategies.
    └───────────┬─────────────┘
                ▼
    ┌─────────────────────────┐
    │  Layer 4: Evidence      │    Validates every claim
    │  Validator              │    against code, docs,
    │                         │    tickets, graph, SME notes.
    └───────────┬─────────────┘
                ▼
    ┌─────────────────────────┐
    │  Layer 5: Confidence    │    Computes confidence from
    │  Engine                 │    objective evidence counts.
    └───────────┬─────────────┘
                ▼
    ┌─────────────────────────┐
    │  Layer 6: Response      │    Merges, deduplicates,
    │  Composer               │    formats final answer
    │                         │    with citations.
    └─────────────────────────┘
    ```

    ### Modular Specialist Agents

    RELIQ operates using a modular set of specialist agents, each with dedicated prompts, tools, and retrieval strategies. New agents can be added to the platform without changing the orchestration or planning architecture. Below is the initial set of agents:

    | # | Agent | Responsibility | Primary Retrieval |
    | :--- | :--- | :--- | :--- |
    | 1 | **Application Understanding** | Explains what an application does, generates narratives | Graph neighborhood + semantic IR |
    | 2 | **Business Rule Extraction** | Discovers rules hidden in COBOL paragraphs | AST conditional scan + LLM enrichment |
    | 3 | **Business Intent Reconstruction** | Infers WHY code exists, reconstructs business purpose | Graph + documents + tickets |
    | 4 | **Requirement Mapper** | Maps requirements to code, DB2, JCL, APIs | Lexical + graph traversal |
    | 5 | **Impact Analysis** | Multi-hop graph traversal, blast radius estimation | BFS over dependency graph |
    | 6 | **Change Simulation** | Predicts what breaks if X is changed | Impact graph + risk scoring |
    | 7 | **Dependency Explorer** | Pure graph reasoning — calls, copybooks, datasets | Graph queries |
    | 8 | **Documentation Search** | Searches PDFs, Word, Wiki, Confluence, emails | Vector search over document chunks |
    | 9 | **Historical Reasoning** | Answers "why was this changed in 2018?" | Git history + ticket correlation |
    | 10 | **SME Knowledge** | Reads and applies human annotations and tribal knowledge | SME annotation store |
    | 11 | **Testing Advisor** | Suggests regression scope, affected test cases, risk | Impact graph + test coverage |
    | 12 | **Business Process Reconstructor** | Reconstructs end-to-end workflows | Multi-hop graph + JCL step flow |

    ### Planner Task Graph Example

    Query: *"Why is a customer rejected during ATM withdrawal?"*

    ```
    Planner Decomposition:
    │
    ├── Task 1: Find ATM withdrawal flow (Agent: Business Process)
    ├── Task 2: Find validation/rejection rules (Agent: Business Rule)
    ├── Task 3: Find DB2 tables involved (Agent: Dependency Explorer)
    ├── Task 4: Find requirement documents (Agent: Documentation Search)
    ├── Task 5: Find previous tickets/incidents (Agent: Historical Reasoning)
    ├── Task 6: Check SME annotations (Agent: SME Knowledge)
    │
    └── Merge → Evidence Validation → Confidence Scoring → Response Composition
    ```

    ---

    ## 6. Knowledge Graph Schema

    The knowledge graph is the system of record for relationships. LLMs never invent graph relationships. Relationships are derived from deterministic analysis or explicitly supported by evidence.

    ### Entity Types (30+ Node Types)

    ```
    Code Entities                    Documentation Entities
    ─────────────                    ──────────────────────
    program                          requirement
    paragraph                        design_document
    copybook                         architecture_document
    variable                         knowledge_article
    file                             confluence_page
                                    email

    Data Entities                    Operational Entities
    ─────────────                    ────────────────────
    table                            jira_ticket
    column                           change_request
    index                            incident_report
    dataset                          release_note
    vsam_file                        root_cause_analysis
                                    production_fix

    Execution Entities               Business Entities
    ──────────────────               ─────────────────
    jcl_job                          business_rule
    jcl_step                         business_process
    proc                             business_domain
    cics_transaction                 business_capability
    cics_map                         policy
    bms_map                          product
                                    service
                                    customer_journey

    Integration Entities             Human Entities
    ─────────────────────            ──────────────
    api_endpoint                     sme (subject matter expert)
    mq_queue                         team
    kafka_topic                      annotation
    stored_procedure                 sme_note
    batch_schedule
    control_card
    ```

    ### Edge Types (Relationship Types)

    ```
    Code Relationships               Knowledge Relationships
    ──────────────────               ───────────────────────
    CALLS                            DOCUMENTED_BY
    PERFORMS                         REQUIRED_BY
    USES_COPYBOOK                    REFERENCED_IN_TICKET
    INCLUDES                         RELATED_TO_INCIDENT
    CONTAINS                         ANNOTATED_BY
    DECLARES                         EXPLAINED_BY_SME

    Data Relationships               Business Relationships
    ──────────────────               ──────────────────────
    READS_TABLE                      IMPLEMENTS_RULE
    WRITES_TABLE                     PART_OF_PROCESS
    UPDATES_TABLE                    SERVES_CAPABILITY
    READS_FILE                       GOVERNED_BY_POLICY
    WRITES_FILE                      AFFECTS_PRODUCT
    READS_DATASET
    WRITES_DATASET

    Execution Relationships          Historical Relationships
    ─────────────────────            ───────────────────────
    EXECUTES                         CHANGED_BY_COMMIT
    TRIGGERS                         FIXED_BY_TICKET
    INVOKES                          INTRODUCED_BY_INCIDENT
    SCHEDULES                        DEPLOYED_IN_RELEASE
    SENDS_TO_QUEUE
    PUBLISHES_TO_TOPIC
    ```

    ### Entity Schema (Rust)

    ```rust
    pub struct EstateEntity {
        pub id: String,                                    // Deterministic hash ID
        pub kind: String,                                  // Entity type (from above)
        pub name: String,                                  // Human-readable name
        pub properties: HashMap<String, serde_json::Value>, // Flexible metadata
        pub source_files: Vec<String>,                     // Originating files
        pub line_count: usize,                             // Lines of code (if applicable)
    }

    pub struct DependencyEdge {
        pub from_id: String,         // Source entity ID
        pub to_id: String,           // Target entity ID
        pub rel_type: String,        // Relationship type (from above)
        pub source_file: String,     // File where relationship was discovered
        pub line: Option<usize>,     // Line number of evidence
        pub properties: HashMap<String, serde_json::Value>,
        pub user_asserted: bool,     // Was this manually added by an SME?
    }
    ```

    ---

    ## 7. Knowledge Schema — Document & Evidence Model

    ### DocumentChunk Schema

    Every non-code artifact — requirements, tickets, PDFs, emails, Confluence pages — is normalized into a common `DocumentChunk` format.

    ```rust
    pub struct DocumentChunk {
        // Identity
        pub id: Uuid,
        pub document_id: Uuid,
        pub chunk_index: u32,

        // Source
        pub source_type: SourceType,
        pub source_system: String,    // "jira", "confluence", "git", "local"
        pub source_id: String,        // External ID (Jira key, commit SHA, etc.)
        pub source_url: Option<String>,

        // Content
        pub title: String,
        pub body: String,
        pub summary: Option<String>,

        // Metadata
        pub author: Option<String>,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
        pub tags: Vec<String>,
        pub metadata: serde_json::Value,

        // AI
        pub embedding: Option<Vec<f32>>,
        pub keywords: Vec<String>,
        pub extracted_entities: Vec<EntityRef>,

        // Graph Links (discovered by entity linking)
        pub linked_programs: Vec<String>,
        pub linked_copybooks: Vec<String>,
        pub linked_tables: Vec<String>,
        pub linked_requirements: Vec<String>,
        pub linked_tickets: Vec<String>,
        pub linked_business_rules: Vec<String>,
    }

    pub enum SourceType {
        // Documentation
        Requirement,
        DesignDocument,
        ArchitectureDocument,
        KnowledgeArticle,

        // Ticketing
        JiraTicket,
        ServiceNowIncident,
        ChangeRequest,

        // Collaboration
        ConfluencePage,
        SharePointPage,
        Wiki,

        // Version Control
        GitCommit,
        PullRequest,
        ReleaseNote,

        // Files
        Pdf,
        Word,
        Markdown,
        Text,
        Email,

        // Internal
        SMEAnnotation,
        BusinessRule,
    }
    ```

    ### Document Adapter Trait

    ```rust
    pub trait DocumentAdapter: Send + Sync {
        fn adapter_name(&self) -> &str;
        fn authenticate(&self) -> Result<()>;
        fn discover_documents(&self) -> Result<Vec<DocumentRef>>;
        fn fetch_document(&self, id: &str) -> Result<RawDocument>;
        fn normalize(&self, doc: RawDocument) -> Result<Document>;
        fn chunk(&self, doc: Document) -> Result<Vec<DocumentChunk>>;
        fn sync(&self) -> Result<SyncResult>;
    }
    ```

    ### First Connectors (Ship Order)

    1. ✅ Local Files (PDF, Word, Markdown, Text)
    2. ✅ Git (commits, PR descriptions, blame history)
    3. ✅ Jira
    4. ✅ Confluence
    5. 🔜 ServiceNow
    6. 🔜 SharePoint
    7. 🔜 IBM DOORS
    8. 🔜 CA7 / Control-M (batch schedules)

    ---

    ## 8. Business Rule Extraction Pipeline

    ### Pipeline Architecture

    ```
    Source Code
        │
        ▼
    ┌───────────────────────┐
    │  COBOL Parser (AST)   │    Deterministic. No AI.
    │  Paragraph extraction │
    │  Conditional trees    │
    │  COMPUTE blocks       │
    │  EVALUATE/IF chains   │
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Candidate Filter     │    Score paragraphs by
    │  (business_score)     │    business logic density:
    │                       │    conditionals, arithmetic,
    │                       │    validation patterns,
    │                       │    domain keywords.
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Context Assembly     │    For each candidate:
    │                       │    - Paragraph source
    │                       │    - Variable definitions
    │                       │    - Copybook fields
    │                       │    - DB2 table references
    │                       │    - Calling program chain
    │                       │    - Related documents
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  LLM Enrichment       │    OpenAI structured output:
    │  (GPT-4o)             │    - Business rule description
    │                       │    - Business intent (WHY)
    │                       │    - Conditions
    │                       │    - Actions
    │                       │    - Exceptions
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Evidence Linking      │    Cross-reference rule with:
    │                       │    - Requirement documents
    │                       │    - Jira tickets
    │                       │    - SME annotations
    │                       │    - Historical changes
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Confidence Scoring    │    Score based on evidence
    │                       │    source count.
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Business Rule Store   │    Persist in knowledge graph
    │                       │    as entities + edges.
    └───────────────────────┘
    ```

    ### Business Rule Output Schema

    ```rust
    pub struct BusinessRule {
        pub id: String,
        pub description: String,             // "Customers under 18 are not eligible..."
        pub intent: String,                  // WHY this rule exists
        pub conditions: Vec<String>,         // ["AGE < 18"]
        pub actions: Vec<String>,            // ["MOVE 'N' TO WS-ELIGIBLE"]
        pub exceptions: Vec<String>,         // Edge cases
        pub source_program: String,          // Program containing the rule
        pub source_paragraph: String,        // Specific paragraph
        pub source_lines: (usize, usize),   // Line range
        pub source_copybooks: Vec<String>,   // Referenced copybooks
        pub related_tables: Vec<String>,     // DB2 tables involved
        pub related_requirements: Vec<String>,
        pub related_tickets: Vec<String>,
        pub sme_annotations: Vec<String>,
        pub confidence: ConfidenceScore,
        pub extraction_method: ExtractionMethod,
    }

    pub enum ExtractionMethod {
        AstDeterministic,     // Extracted purely from AST patterns
        LlmEnriched,          // AST candidate + LLM interpretation
        DocumentCorrelated,   // Matched to a requirement/ticket
        SmeAsserted,          // Manually defined by an SME
    }

    pub struct ConfidenceScore {
        pub score: f64,                     // 0.0 — 1.0
        pub level: ConfidenceLevel,         // High / Medium / Low
        pub evidence_count: usize,
        pub evidence_sources: Vec<String>,  // ["ast", "requirement", "ticket", "sme"]
        pub reasoning: String,              // Why this confidence level
    }

    pub enum ConfidenceLevel {
        High,     // Multiple corroborating sources
        Medium,   // AST + at least one external source
        Low,      // AST inference only, no corroboration
    }
    ```

    ---

    ## 9. Requirement → Code Mapping Pipeline

    ### Input

    A natural language requirement: *"Increase ATM withdrawal limit from $500 to $1000"*

    ### Pipeline

    ```
    Requirement Text
        │
        ▼
    ┌───────────────────────┐
    │  Entity Extraction     │    Extract key terms:
    │                       │    "ATM", "withdrawal",
    │                       │    "limit", "$500", "$1000"
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Knowledge Graph       │    Find matching entities:
    │  Search               │    Programs, tables, copybooks
    │                       │    with "ATM", "WITHDRAWAL",
    │                       │    "LIMIT" in names/properties
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Impact Expansion      │    For each matched entity,
    │                       │    traverse dependencies:
    │                       │    CALLS, USES_COPYBOOK,
    │                       │    READS_TABLE, EXECUTES
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Business Rule Match   │    Find business rules
    │                       │    related to "withdrawal"
    │                       │    and "limit"
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Complexity Estimator  │    Count affected artifacts,
    │                       │    estimate LOC changes,
    │                       │    regression scope.
    └───────────────────────┘
    ```

    ### Output Schema

    ```json
    {
    "requirement": "Increase ATM withdrawal limit from $500 to $1000",
    "business_capability": "ATM Cash Management",
    "affected_artifacts": {
        "programs": ["ATMWITDL", "ATMVALID", "ATMAUTH"],
        "copybooks": ["CPYATM01", "CPYLIMIT"],
        "jcl_jobs": ["ATMBTCH1"],
        "db2_tables": ["CUSTOMER_LIMITS", "ATM_CONFIG"],
        "screens": ["SCRN0042"],
        "apis": ["/api/atm/withdraw"],
        "mq_queues": ["ATM.REQUEST.Q"],
        "batch_jobs": ["NIGHTLY_LIMIT_RESET"],
        "stored_procedures": ["SP_CHECK_LIMIT"]
    },
    "business_rules_affected": [
        {
        "rule": "Withdrawal amount must not exceed customer daily limit",
        "program": "ATMVALID",
        "paragraph": "CHECK-LIMIT",
        "confidence": "high"
        }
    ],
    "downstream_impacts": [...],
    "estimated_complexity": "medium",
    "estimated_regression_scope": "12 programs, 3 JCL jobs, 2 batch schedules",
    "unknown_areas": ["MQ consumer MQATM02 — no source available"],
    "evidence": [...]
    }
    ```

    ---

    ## 10. Change Simulation Engine

    ### Purpose

    Given a proposed change, predict what will break before any code is modified.

    ### Architecture

    ```
    Change Description
        │
        ▼
    ┌───────────────────────┐
    │  Change Parser         │    Identify the artifact
    │                       │    being changed (program,
    │                       │    copybook, table, field)
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Blast Radius          │    Multi-hop BFS over
    │  Calculator           │    dependency graph.
    │                       │    Configurable depth (1-5).
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Risk Scorer           │    Score each affected
    │                       │    artifact by:
    │                       │    - Direct dependency (high)
    │                       │    - Transitive (medium)
    │                       │    - Historical incident (high)
    │                       │    - Business criticality
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Test Recommender      │    Suggest test cases
    │                       │    based on affected
    │                       │    programs and JCL jobs.
    └───────────┬───────────┘
                ▼
    ┌───────────────────────┐
    │  Reviewer Recommender  │    Suggest SMEs who have
    │                       │    annotated or modified
    │                       │    the affected code.
    └───────────────────────┘
    ```

    ### Output

    ```json
    {
    "change": "Modify withdrawal validation in ATMVALID",
    "risk_score": 7.2,
    "risk_level": "high",
    "programs_impacted": 12,
    "copybooks_impacted": 4,
    "db2_tables": 3,
    "jcl_jobs": 2,
    "batch_schedules": 1,
    "screens": 1,
    "mq_queues": 1,
    "estimated_regression_scope": "24 programs",
    "suggested_test_cases": [...],
    "suggested_reviewers": ["john.smith", "maria.garcia"],
    "production_risks": [
        "ATMVALID is called by 8 programs across 3 batch cycles",
        "Last incident on this module: INC-2024-0312 (data truncation)"
    ],
    "confidence": { "score": 0.85, "level": "high" },
    "evidence": [...]
    }
    ```

    ---

    ## 11. Confidence Engine

    ### Scoring Formula

    Every AI-generated answer receives a confidence score computed from objective evidence, **never from LLM self-assessment**.

    ```
    Confidence = Σ (source_weight × presence)

    Where:
    Requirement document match     = +0.25
    Ticket / incident match        = +0.20
    External documentation match   = +0.20
    AST / static analysis evidence = +0.15
    SME annotation match           = +0.15
    LLM inference only             = +0.05
    ```

    ### Confidence Levels

    | Level | Score Range | Meaning |
    | :--- | :--- | :--- |
    | **High** | 0.70 – 1.00 | Multiple corroborating sources. Trusted. |
    | **Medium** | 0.40 – 0.69 | AST evidence + at least one external source. Likely correct. |
    | **Low** | 0.00 – 0.39 | Inference only. No corroborating documentation. May be wrong. |

    ### Display Rule

    Every answer in the Investigation Workspace displays its confidence level with a visual indicator and lists the contributing evidence sources.

    ---

    ## 12. Evidence Engine

    Evidence is a first-class object. Every generated conclusion must reference one or more EvidenceLinks. Evidence can originate from:
    - Source code
    - Requirements
    - Design documents
    - Tickets
    - SME annotations
    - Historical changes
    - Production incidents
    - Database schemas

    Evidence must always be traceable back to its origin.

    ### Evidence Chain Structure

    ```rust
    pub struct EvidenceChain {
        pub claim: String,              // The AI's statement
        pub chain: Vec<EvidenceLink>,   // Ordered evidence
        pub confidence: ConfidenceScore,
    }

    pub struct EvidenceLink {
        pub source_type: EvidenceSourceType,
        pub source_ref: String,         // File path, ticket ID, document URL
        pub excerpt: String,            // Relevant excerpt
        pub line_range: Option<(usize, usize)>,
        pub relevance_score: f32,
    }

    pub enum EvidenceSourceType {
        SourceCode,          // COBOL paragraph, line reference
        AstAnalysis,         // Deterministic parser output
        GraphRelationship,   // Knowledge graph edge
        RequirementDocument, // Linked requirement
        TicketHistory,       // Jira/ServiceNow ticket
        IncidentReport,      // Production incident
        SmeAnnotation,       // Human expert note
        GitHistory,          // Commit message, blame
        Documentation,       // PDF, Word, Confluence
        LlmInference,       // AI-generated (lowest weight)
    }
    ```

    ### Evidence Validation Rules

    1. Every claim must have at least one `EvidenceLink`.
    2. If the only evidence is `LlmInference`, confidence is automatically `Low`.
    3. Authoritative enterprise sources (requirements, approved documentation, SME annotations, and validated policies) take precedence over LLM inference.
    4. `RequirementDocument` + `SourceCode` together yield `High` confidence.
    5. Missing evidence is displayed explicitly: *"No documentation found for this rule."*

    ---

    ## 13. Retrieval Strategy — Hybrid Graph RAG

    ### Architecture

    ```
    User Query
        │
        ├──→ Lexical Search (exact match in entity names, code identifiers)
        │
        ├──→ Semantic Vector Search (embedding similarity over code chunks + documents)
        │
        ├──→ Knowledge Graph Traversal (multi-hop BFS over entity/edge graph)
        │
        ├──→ Document Search (vector search over DocumentChunk corpus)
        │
        ├──→ Business Rule Search (match against extracted business rules)
        │
        ├──→ Historical Search (Git commits, tickets, incidents by keyword)
        │
        └──→ SME Annotation Search (human annotations matching query terms)
            │
            ▼
        ┌─────────────────┐
        │  RRF Merge       │    Reciprocal Rank Fusion
        │  (k=60)          │    across all retrieval modes
        └───────┬─────────┘
                ▼
        ┌─────────────────┐
        │  Context Assembly│    Dedup, rank, truncate
        │                  │    to LLM context window
        └───────┬─────────┘
                ▼
        ┌─────────────────┐
        │  LLM Generation  │    GPT-4o with structured
        │                  │    citation prompt
        └───────┬─────────┘
                ▼
        ┌─────────────────┐
        │  Evidence        │    Validate citations
        │  Validation      │    against retrieved sources
        └─────────────────┘
    ```

    ### Retrieval Priority

    Context assembly prioritizes evidence over similarity:

    1. **Deterministic graph results** (highest priority — exact matches from the knowledge graph)
    2. **Business rule matches** (extracted rules matching query terms)
    3. **SME annotations** (human expert knowledge)
    4. **Document matches** (requirements, tickets, design docs)
    5. **Lexical code matches** (exact identifier matches in source)
    6. **Semantic vector matches** (conceptual similarity — lowest priority)

    ---

    ## 14. UI/UX — Investigation Workspace

    ### Home Screen

    ```
    ┌─────────────────────────────────────────────────────────┐
    │                                                           │
    │           What do you want to understand?                │
    │                                                           │
    │           [________________________________________]     │
    │                                                           │
    │  Recent Investigations                                    │
    │  ─────────────────────                                    │
    │  ● ATM Withdrawal Flow              2 hours ago          │
    │  ● Mortgage Eligibility Validation   Yesterday           │
    │  ● Payroll Batch Processing          3 days ago          │
    │  ● Card Transaction Authorization    1 week ago          │
    │                                                           │
    │  Suggested                                                │
    │  ─────────                                                │
    │  ○ Explain Customer Onboarding                           │
    │  ○ Trace Account Balance Updates                         │
    │  ○ Find Duplicate Business Rules                         │
    │  ○ Show Entry Points                                     │
    │                                                           │
    │  Estate Summary                                           │
    │  ──────────────                                           │
    │  Programs: 12,456    Tables: 891    Rules: 2,340         │
    │  Copybooks: 8,234    Jobs: 1,456   Confidence: 78%      │
    │                                                           │
    └─────────────────────────────────────────────────────────┘
    ```

    ### Investigation Workspace Layout

    ```
    ┌─────────────────────────────────────────────────────────────────┐
    │ Investigation: ATM Withdrawal Flow                    [Save][Share] │
    ├───────────────┬─────────────────────────────────────────────────┤
    │               │                                                   │
    │ Evidence      │  Investigation Notebook                          │
    │ Panel         │  ─────────────────────                           │
    │               │                                                   │
    │ ┌───────────┐ │  ## Summary                                     │
    │ │ Programs  │ │  The ATM withdrawal flow processes customer      │
    │ │ ATMWITDL  │ │  cash requests through validation, fraud         │
    │ │ ATMVALID  │ │  screening, authorization, and settlement.       │
    │ │ ATMAUTH   │ │                                                   │
    │ └───────────┘ │  ## Business Flow Diagram                       │
    │               │  ┌──────┐──►┌──────┐──►┌──────┐──►┌──────┐     │
    │ ┌───────────┐ │  │Input │   │Valid.│   │Auth  │   │Settle│     │
    │ │ DB2       │ │  └──────┘   └──────┘   └──────┘   └──────┘     │
    │ │ CUST_LIMIT│ │                                                   │
    │ │ ATM_CONFIG│ │  ## Business Rules (Confidence: High)            │
    │ └───────────┘ │  ┌─────────────────────────────────────────┐    │
    │               │  │ Rule: Withdrawal ≤ daily limit           │    │
    │ ┌───────────┐ │  │ Evidence: ATMVALID.CHECK-LIMIT (L:142)  │    │
    │ │ Tickets   │ │  │ Requirement: REQ-ATM-042               │    │
    │ │ ATM-1234  │ │  │ Confidence: ████████░░ 85%             │    │
    │ │ INC-0312  │ │  └─────────────────────────────────────────┘    │
    │ └───────────┘ │                                                   │
    │               │  ## Impact Analysis                              │
    │ ┌───────────┐ │  12 programs, 3 JCL jobs, 2 batch schedules     │
    │ │ SMEs      │ │                                                   │
    │ │ J. Smith  │ │  ## Historical Context                           │
    │ └───────────┘ │  Last changed: 2023-08-15 (INC-0312 fix)        │
    │               │                                                   │
    ├───────────────┴─────────────────────────────────────────────────┤
    │ Bottom Panel: [Code] [Graph] [Terminal] [SQL] [Debug]           │
    └─────────────────────────────────────────────────────────────────┘
    ```

    ### Key UI Principles

    1. **Investigations are the primary artifact**, not files.
    2. **The Investigation Workspace is the primary experience.** The IDE remains a first-class editing environment that developers can transition into seamlessly once sufficient understanding has been established (via the bottom panel or file explorer).
    3. **Evidence cards** accompany every AI-generated claim.
    4. **Confidence indicators** are always visible.
    5. **Investigations are saved and shareable** — they become institutional knowledge.
    6. **The graph is contextual** — never show 20,000 nodes; only show what's relevant to the current investigation.
    7. **Investigation First**: Every user interaction should produce a reusable investigation artifact whenever practical. Investigations are persistent knowledge assets that can be annotated, shared, versioned, and revisited. Chats are transient; investigations are permanent.

    ---

    ## 15. Database Schema

    SQLite is the primary local graph store. PostgreSQL is the primary enterprise data store. The graph database schema and access queries are mediated by a storage-agnostic abstraction layer (in the `graph` and `cache-db` crates). This allows alternative graph backends (e.g., Apache AGE or Neo4j) to be integrated in the future without changing higher-level reasoning or application services.

    ### SQLite (Local — Extended from Current)

    ```sql
    -- Existing tables (preserved)
    CREATE TABLE indexed_files (...);
    CREATE TABLE file_analysis (...);
    CREATE TABLE estate_entities (...);
    CREATE TABLE estate_edges (...);
    CREATE TABLE estate_files (...);
    CREATE TABLE estate_stats (...);
    CREATE TABLE estate_feedback (...);
    CREATE TABLE vector_chunks (...);
    CREATE TABLE vector_meta (...);
    CREATE TABLE viewer_cache (...);

    -- NEW: Document storage
    CREATE TABLE documents (
        id TEXT PRIMARY KEY,
        document_id TEXT NOT NULL,
        chunk_index INTEGER DEFAULT 0,
        source_type TEXT NOT NULL,
        source_system TEXT NOT NULL,
        source_id TEXT,
        source_url TEXT,
        title TEXT NOT NULL,
        body TEXT NOT NULL,
        summary TEXT,
        author TEXT,
        created_at TEXT,
        updated_at TEXT,
        tags_json TEXT,
        metadata_json TEXT,
        embedding BLOB,
        keywords_json TEXT,
        linked_entities_json TEXT
    );

    -- NEW: Business rules
    CREATE TABLE business_rules (
        id TEXT PRIMARY KEY,
        description TEXT NOT NULL,
        intent TEXT,
        conditions_json TEXT,
        actions_json TEXT,
        exceptions_json TEXT,
        source_program TEXT,
        source_paragraph TEXT,
        source_line_start INTEGER,
        source_line_end INTEGER,
        source_copybooks_json TEXT,
        related_tables_json TEXT,
        related_requirements_json TEXT,
        related_tickets_json TEXT,
        sme_annotations_json TEXT,
        confidence_score REAL,
        confidence_level TEXT,
        evidence_json TEXT,
        extraction_method TEXT,
        created_at TEXT,
        updated_at TEXT
    );

    -- NEW: Investigations
    CREATE TABLE investigations (
        id TEXT PRIMARY KEY,
        title TEXT NOT NULL,
        query TEXT NOT NULL,
        narrative_md TEXT,
        evidence_json TEXT,
        business_rules_json TEXT,
        affected_artifacts_json TEXT,
        flow_diagram_json TEXT,
        confidence_json TEXT,
        created_by TEXT,
        created_at TEXT,
        updated_at TEXT,
        shared INTEGER DEFAULT 0,
        tags_json TEXT
    );

    -- NEW: SME annotations
    CREATE TABLE sme_annotations (
        id TEXT PRIMARY KEY,
        entity_id TEXT NOT NULL,
        entity_kind TEXT NOT NULL,
        entity_name TEXT NOT NULL,
        annotation_type TEXT NOT NULL,  -- 'intent', 'warning', 'assumption', 'rule'
        content TEXT NOT NULL,
        author TEXT NOT NULL,
        created_at TEXT,
        confidence_boost REAL DEFAULT 0.15
    );

    -- NEW: Change event queue
    CREATE TABLE change_events (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        event_type TEXT NOT NULL,       -- 'file_changed', 'document_added', 'ticket_updated'
        target_path TEXT,
        priority INTEGER DEFAULT 5,    -- 1=highest, 10=lowest
        payload_json TEXT,
        status TEXT DEFAULT 'pending',  -- 'pending', 'processing', 'done', 'failed'
        created_at TEXT,
        processed_at TEXT
    );

    -- NEW: Historical correlation
    CREATE TABLE historical_events (
        id TEXT PRIMARY KEY,
        event_type TEXT NOT NULL,       -- 'commit', 'ticket', 'incident', 'release'
        source_id TEXT,                 -- commit SHA, ticket ID
        summary TEXT,
        affected_files_json TEXT,
        affected_entities_json TEXT,
        author TEXT,
        timestamp TEXT,
        metadata_json TEXT
    );
    ```

    ### PostgreSQL (Enterprise Server)

    The enterprise server mirrors the SQLite schema with additional multi-tenant support:

    ```sql
    -- All tables above + team management
    CREATE TABLE teams (id UUID PRIMARY KEY, name TEXT, ...);
    CREATE TABLE team_members (team_id UUID, user_id UUID, role TEXT, ...);
    CREATE TABLE sync_log (id SERIAL, desktop_id UUID, last_sync TIMESTAMP, ...);
    ```

    ---

    ## 16. API Contracts

    ### New API Routes (extending current router)

    ```
    # Investigations
    POST   /v1/projects/{id}/investigations              Create investigation
    GET    /v1/projects/{id}/investigations               List investigations
    GET    /v1/projects/{id}/investigations/{inv_id}      Get investigation
    PUT    /v1/projects/{id}/investigations/{inv_id}      Update investigation
    DELETE /v1/projects/{id}/investigations/{inv_id}      Delete investigation

    # Business Rules
    GET    /v1/projects/{id}/business-rules               List extracted rules
    GET    /v1/projects/{id}/business-rules/{rule_id}     Get rule with evidence
    POST   /v1/projects/{id}/business-rules/extract       Trigger extraction

    # Requirement Mapping
    POST   /v1/projects/{id}/requirements/map             Map requirement → code

    # Change Simulation
    POST   /v1/projects/{id}/simulate-change              Run change simulation

    # Document Ingestion
    POST   /v1/projects/{id}/documents/ingest             Ingest documents
    GET    /v1/projects/{id}/documents                     List documents
    POST   /v1/projects/{id}/documents/sync               Sync external sources

    # SME Annotations
    POST   /v1/projects/{id}/annotations                  Create annotation
    GET    /v1/projects/{id}/annotations                  List annotations
    GET    /v1/projects/{id}/annotations/entity/{eid}     Get annotations for entity

    # Business Processes
    GET    /v1/projects/{id}/processes                     List reconstructed processes
    GET    /v1/projects/{id}/processes/{proc_id}           Get process flow

    # Historical
    GET    /v1/projects/{id}/history/entity/{eid}          Get change history for entity
    POST   /v1/projects/{id}/history/correlate             Correlate ticket to code

    # AI Chat (existing, enhanced)
    POST   /v1/projects/{id}/chat                          Enhanced with planner
    POST   /v1/projects/{id}/chat/stream                   Streaming with evidence
    ```

    ---

    ## 17. LLM Prompts

    ### System Prompt — Application Understanding Agent

    ```
    You are a mainframe application understanding expert for the RELIQ platform.

    Your role is to explain enterprise applications — not to write code.

    RULES:
    1. Answer WHY before HOW.
    2. Every claim MUST cite evidence: program name, paragraph, line number,
    copybook, table, requirement document, ticket ID, or SME annotation.
    3. If evidence is insufficient, state: "Insufficient evidence. Confidence: Low."
    4. Never hallucinate business intent. If you cannot determine WHY, say so.
    5. Prefer documentation evidence over inference.
    6. Structure answers as: Summary → Business Flow → Business Rules →
    Evidence → Impact → Confidence.

    CONTEXT FORMAT:
    You will receive context from multiple retrieval modes:
    - [GRAPH] Knowledge graph entities and relationships
    - [CODE] Source code excerpts with line numbers
    - [DOC] Requirement documents, design docs, tickets
    - [RULE] Extracted business rules
    - [SME] Subject matter expert annotations
    - [HISTORY] Git commits, incident reports, change requests

    Prioritize [DOC], [SME], and [RULE] over [CODE] for business intent.
    Prioritize [CODE] and [GRAPH] for technical accuracy.
    ```

    ### System Prompt — Business Rule Extraction

    ```
    You are a business rule analyst for IBM Mainframe COBOL applications.

    Given a COBOL paragraph with its context (variables, copybooks, tables),
    extract the business rule it implements.

    OUTPUT FORMAT (JSON):
    {
    "description": "Human-readable business rule in plain English",
    "intent": "WHY this rule exists (business purpose)",
    "conditions": ["List of conditions checked"],
    "actions": ["List of actions taken"],
    "exceptions": ["Edge cases or overrides"],
    "domain": "Business domain (e.g., 'ATM', 'Lending', 'Payroll')",
    "confidence_note": "Any uncertainty about the interpretation"
    }

    RULES:
    1. Never just translate COBOL to English. Explain the BUSINESS meaning.
    2. Use domain terminology, not programming terminology.
    3. If the intent is unclear, say "Intent unclear — requires SME validation."
    4. Reference specific variable names and copybook fields as evidence.
    ```

    ---

    ## 18. RAG Architecture

    ### Embedding Strategy

    | Content Type | Embedding Model | Chunk Size | Overlap |
    | :--- | :--- | :--- | :--- |
    | COBOL paragraphs | text-embedding-3-small | ~500 tokens | 50 tokens |
    | Business rules | text-embedding-3-small | Full rule | None |
    | Documents (PDF/Word) | text-embedding-3-small | 512 tokens | 64 tokens |
    | Tickets/incidents | text-embedding-3-small | Full ticket | None |
    | SME annotations | text-embedding-3-small | Full annotation | None |

    ### Retrieval Pipeline

    ```
    Query → Intent Classification
        │
        ├── "overview" → Project Overview Agent (no RAG needed)
        ├── "impact"   → Impact Agent (graph-first retrieval)
        ├── "why"      → Business Intent Agent (doc-first retrieval)
        ├── "what if"  → Change Simulation Agent (graph + risk scoring)
        └── default    → Hybrid retrieval (all modes)
            │
            ├── Lexical: entity name matching in graph
            ├── Graph: BFS/DFS over knowledge graph
            ├── Vector: cosine similarity over embeddings
            ├── Document: vector search over document corpus
            ├── Rule: keyword match over business rules
            └── History: keyword match over historical events
                │
                └── RRF Merge (k=60) → Context Assembly → LLM
    ```

    ---

    ## 19. Multi-Agent Workflow

    ### Agent Communication Protocol

    Agents never communicate directly. All communication flows through the Planner.

    ```
    Planner
        │
        ├──→ Task Queue
        │       │
        │       ├── Task 1 → Agent A → Result 1
        │       ├── Task 2 → Agent B → Result 2
        │       ├── Task 3 → Agent C → Result 3
        │       └── Task 4 → Agent D → Result 4
        │
        ├──← Results collected
        │
        ├──→ Evidence Validator
        │
        ├──→ Confidence Engine
        │
        └──→ Response Composer → Final Answer
    ```

    ### Agent Interface (Rust Trait)

    ```rust
    pub trait SpecialistAgent: Send + Sync {
        fn agent_name(&self) -> &str;
        fn can_handle(&self, intent: &QueryIntent) -> bool;

        fn execute(
            &self,
            task: &AgentTask,
            store: &EstateSnapshot,
            documents: &DocumentStore,
            rules: &BusinessRuleStore,
        ) -> AgentResult;
    }

    pub struct AgentTask {
        pub task_id: String,
        pub query: String,
        pub intent: QueryIntent,
        pub focus_entities: Vec<String>,
        pub context_budget: usize,       // Max tokens for this agent
    }

    pub struct AgentResult {
        pub task_id: String,
        pub agent: String,
        pub answer: String,
        pub evidence: Vec<EvidenceLink>,
        pub confidence: ConfidenceScore,
        pub entities_referenced: Vec<String>,
    }
    ```

    ---

    ## 20. Event Pipeline — Incremental Indexing

    ### Event Bus Architecture

    ```
    Change Sources                    Event Bus                Processing
    ──────────────                    ─────────                ──────────

    File Save         ─┐
    Git Pull           ├──→  ┌────────────────┐     ┌──────────────────┐
    Jira Update        │     │  Change Event   │────→│  Priority Queue  │
    Confluence Sync    ├──→  │  Queue          │     │                  │
    PDF Upload         │     │  (SQLite table) │     │  High: file save │
    SME Annotation     ├──→  │                 │     │  Med:  git pull  │
    Ticket Changed     ─┘    └────────────────┘     │  Low:  doc import│
                                                    └────────┬─────────┘
                                                            │
                        ┌──────────────────────────────────────┘
                        ▼
            ┌────────────────┐
            │  Dependency-   │
            │  Aware         │
            │  Scheduler     │
            │                │
            │  If COPYBOOK A │
            │  changes:      │
            │  → re-analyze  │
            │    Program 1   │
            │    Program 2   │
            │    Program 3   │
            └────────┬───────┘
                        │
            ┌───────────┼───────────┐
            ▼           ▼           ▼
    ┌─────────┐ ┌─────────┐ ┌─────────┐
    │ Parser  │ │ Graph   │ │ Vector  │
    │ Worker  │ │ Worker  │ │ Worker  │
    └────┬────┘ └────┬────┘ └────┬────┘
            └───────────┼───────────┘
                        ▼
            ┌────────────────┐
            │ Investigation  │
            │ Cache Refresh  │
            │                │
            │ "ATM Flow"     │
            │ investigation  │
            │ auto-updated   │
            └────────────────┘
    ```

    ---

    ## 21. Caching Strategy

    ### Cache Hierarchy

    | Cache | Storage | TTL | Invalidation |
    | :--- | :--- | :--- | :--- |
    | AST Cache | SQLite `file_analysis` | Until file changes | File fingerprint mismatch |
    | Graph Cache | SQLite `estate_entities/edges` | Until dependency changes | Dependency-aware cascade |
    | Embedding Cache | SQLite `vector_chunks` | Until source changes | Re-embed changed chunks |
    | Business Rule Cache | SQLite `business_rules` | Until source paragraph changes | Re-extract affected rules |
    | Investigation Cache | SQLite `investigations` | Manual refresh or auto-refresh | Change event on affected entities |
    | Viewer Cache | SQLite `viewer_cache` | Until file changes | File mtime mismatch |
    | Document Cache | SQLite `documents` | Until source system sync | Adapter `sync()` detects changes |
    | LLM Response Cache | In-memory (LRU) | 30 minutes | Query hash mismatch |

    ### Fingerprint-Based Invalidation

    The existing `index_fingerprint()` function in `cache-db` computes a SHA-256 hash over file metadata (path, size, mtime). This extends to documents and rules:

    ```
    file_fingerprint = SHA256(path + size + mtime)
    document_fingerprint = SHA256(source_id + updated_at)
    rule_fingerprint = SHA256(source_program + source_paragraph + source_hash)
    ```

    ---

    ## 22. Enterprise Roadmap

    ### Version Timeline

    ```
    ┌──────────────────────────────────────────────────────────────────┐
    │                      RELIQ PRODUCT ROADMAP                        │
    ├────────────┬────────────┬────────────┬────────────┬──────────────┤
    │   v1.0     │   v2.0     │   v3.0     │   v4.0     │    v5.0      │
    │            │            │            │            │              │
    │ Application│ Business   │ Investig.  │ Enterprise │ Business     │
    │ Understand.│ Rules +    │ Workspace  │ Knowledge  │ Process      │
    │ + Graph    │ Req Mapping│ + Planner  │ Sync       │ Intelligence │
    │            │            │ + Agents   │            │              │
    │ Q3 2026    │ Q4 2026    │ Q1 2027    │ Q2 2027    │ Q3 2027      │
    └────────────┴────────────┴────────────┴────────────┴──────────────┘
    ```

    ### v1.0 — Application Understanding (Q3 2026)
    - Enhanced estate analysis with 30+ entity types
    - Application narrative generation
    - Natural language Q&A with evidence citations
    - Confidence scoring on all answers
    - SME annotation system
    - Enhanced impact analysis

    ### v2.0 — Business Intelligence (Q4 2026)
    - Business rule extraction pipeline (AST + LLM)
    - Requirement → code mapping
    - Change simulation engine
    - Document ingestion (local files + Git)
    - Business rule viewer and editor

    ### v3.0 — Investigation Workspace (Q1 2027)
    - Investigation Workspace UI (replace IDE-first paradigm)
    - Hierarchical Reasoning Engine (Planner + Modular Specialist Agents)
    - Investigation notebooks with evidence cards
    - Saved and shareable investigations
    - Contextual graph visualization

    ### v4.0 — Enterprise Knowledge (Q2 2027)
    - Enterprise server (PostgreSQL sync)
    - Jira + Confluence connectors
    - Team knowledge sharing
    - Historical correlation (Git + tickets + incidents)
    - RBAC and audit logging

    ### v5.0 — Business Process Intelligence (Q3 2027)
    - End-to-end business process reconstruction
    - Business process visualization
    - Cross-application dependency analysis
    - Batch schedule integration (CA7, Control-M)
    - Modernization recommendation engine

    ---

    ## 23. Core Domain Model Layer

    To elevate RELIQ from a code dependency tool to a business reasoning platform, a dedicated **Domain Model Layer** sits between the raw Knowledge Graph and the Reasoning Engine. Rather than forcing LLMs to dynamically infer high-level concepts from raw nodes, the system defines these concepts as first-class, structured schema records.

    ```
    ┌────────────────────────────────────────────────────────┐
    │                      UI / UX                           │
    └──────────────────────────▲─────────────────────────────┘
                            │
    ┌──────────────────────────┴─────────────────────────────┐
    │                  Reasoning Layer                       │
    │              (Planner, Specialist Agents)              │
    └──────────────────────────▲─────────────────────────────┘
                            │
    ┌──────────────────────────┴─────────────────────────────┐
    │                 Core Domain Model                      │
    │        (Capabilities, Processes, Modules...)           │
    └──────────────────────────▲─────────────────────────────┘
                            │
    ┌──────────────────────────┴─────────────────────────────┐
    │                 Knowledge Graph                        │
    │        (Unified Code & Documentation Edges)            │
    └──────────────────────────▲─────────────────────────────┘
                            │
    ┌──────────────────────────┴─────────────────────────────┐
    │                 Parser / Adapters                      │
    └────────────────────────────────────────────────────────┘
    ```

    ### Domain Concept Definitions

    1. **Application**: The highest-level logical boundary representing a complete, independent business software system (e.g., `Core Banking System`).
    2. **Business Capability**: The high-level business functions or value streams provided by the application (e.g., `ATM Cash Withdrawal`, `Card Verification`).
    3. **Business Process**: An orchestrated, end-to-end workflow consisting of multiple transactions and batch processing steps (e.g., `Customer Onboarding`, `Monthly Interest Processing`).
    4. **Subsystem**: An architectural grouping of code files, modules, and data stores performing a subset of functions within an application (e.g., `Batch Settlement Processing`).
    5. **Service**: An integration point exposing capability interface contracts (e.g., REST API endpoints, MQ listener processes, Kafka consumer endpoints).
    6. **Component**: A modular, reusable unit of functional logic within a subsystem (e.g., `Interest Accrual Calculator`).
    7. **Module**: An individual compilation or source unit of logic (e.g., a COBOL Program, PL/I Program, or Assembler Module).
    8. **Transaction**: A distinct, short-lived unit of online processing execution (e.g., CICS transaction codes like `CEMT` or CICS map invocations).

    ---

    ## 24. Entity Resolution Layer

    Enterprise systems describe the same conceptual entity differently across various data sources (e.g., COBOL variables vs. Jira tickets vs. Confluence documentation). The **Entity Resolution Layer** standardizes representations to link them to a single canonical entity.

    ```
    Jira Ticket: "ATM Withdrawal Limit" ────────┐
                                                ▼
    Confluence Doc: "ATM Withdrawal Rules" ────►┌────────────────────────┐     ┌────────────────────────┐
                                                │ Entity Linker / Alias  │────►│    Canonical Entity:   │
    COBOL Program: "ATM-WITHDRAW-LIMIT" ───────►│ Resolver Service       │     │  "ATM Withdrawal Limit"│
                                                └────────────────────────┘     └────────────────────────┘
    SME Note: "ATM Daily Limit Check" ──────────▲
    ```

    ### Entity Resolution Pipeline

    1. **Extraction**: The `document-ingestion` and code parsers extract terms, code symbols, and phrase labels.
    2. **Alias Standardization**: Standardizes text representation (lowercase, strip hyphens/underscores/special characters, remove common stop words like "the", "program", "system").
    3. **Synonym Matching**: Applies a localized dictionary lookup (using synonyms like `withdraw`, `withdl`, `wthd`) to map variations.
    4. **LLM Verification**: A background worker periodically runs entity alignment tasks where the LLM resolves highly ambiguous aliases.
    5. **Canonical Entity Generation**: Links all mapped aliases to a single target `estate_entities` record in SQLite/PostgreSQL, preventing duplicate or disconnected nodes in the graph.

    ---

    ## 25. Knowledge Versioning & Event Sourcing

    To guarantee that investigations remain reproducible, RELIQ implements **Knowledge Versioning** backed by an append-only **Event Sourcing** pipeline.

    ### Event Sourcing Pipeline
    All modifications to the codebase, documentation, or SME annotations are captured as immutable events in the `change_events` event log:

    ```
    [File Saved] ──► [Change Event logged] ──► [Graph / Vector update] ──► [Investigation Updated]
    ```

    ### Versioning Mechanics
    1. **Knowledge Snapshot**: Every time an investigation is created or saved, it references a specific `KnowledgeSnapshot` ID (derived from the index fingerprint at that point in time).
    2. **Immutable Paths**: When querying dependencies, the AI traverses a specific version branch of the graph.
    3. **Reproducibility**: Even if a COBOL program is subsequently modified or a business rule is updated, the saved investigation preserves its historical context and evidence links, preventing decay of tribal knowledge.

    ---

    ## 26. Provenance & Metadata Engine

    Every object inside the RELIQ database contains comprehensive **Provenance Metadata** to support regulated enterprise compliance audits.

    ### Provenance Schema
    Every entity, edge, document chunk, and business rule stores:
    - `created_by`: ID of the user or system agent that registered the record.
    - `created_at`: Exact timestamp of creation.
    - `method`: How it was created (`AstDeterministic`, `LlmEnriched`, `SmeAsserted`, `DocumentCorrelated`).
    - `parser_version`: Build metadata of the static parser engine.
    - `llm_model`: The specific LLM model used (e.g., `gpt-4o-2024-05-13`).
    - `prompt_version`: Version hash of the prompt template used.
    - `embedding_model`: Name and version of the text embedding model.
    - `human_validation`: Flag indicating if an SME has reviewed and approved the node/edge (with author and date).

    ---

    ## 27. Separation of Retrieval & Reasoning

    To prevent prompt bloat and make the platform LLM-agnostic, RELIQ strictly separates **Retrieval** from **Reasoning**.

    ```
    ┌─────────────────┐     ┌─────────────────────┐     ┌──────────────────┐
    │    Retriever    │────►│   Context Builder   │────►│     Reasoner     │
    │ (Lexical/Graph) │     │ (Rank & Format JSON)│     │   (LLM Prompt)   │
    └─────────────────┘     └─────────────────────┘     └──────────────────┘
    ```

    1. **Retriever**: Independent modules (`GraphRetriever`, `VectorStore`, `LexicalRetriever`) query SQLite/PostgreSQL to find candidate matches.
    2. **Context Builder**: Combines matches, applies Reciprocal Rank Fusion (RRF), resolves entities, filters duplicates, and formats the output into a standardized, structured JSON context template.
    3. **Reasoner**: Takes the structured JSON context and the query, executes the LLM reasoning loop, and generates the final output. The LLM has zero knowledge of the query logic or database queries; it operates entirely on the provided text context.

    ---

    ## 28. Planner Memory & Observation Layer

    ### Planner Memory
    The Planner agent maintains a localized search cache of previous investigations. When a user creates a new query, the Planner searches past investigations to reuse sub-tasks, reasoning chains, and pre-computed subgraphs, reducing latency and LLM costs.

    ### Observation Layer
    To make reasoning transparent and debuggable, all specialist agents operate under an explicit **Observation Layer** that forces them to write out their thought process using a standardized scientific reasoning loop:

    ```
    User Question ──► Observations ──► Hypotheses ──► Evidence Validation ──► Conclusions
    ```

    - **Observations**: Concrete, undisputed facts extracted from code/docs.
    - **Hypotheses**: Deduced logical possibilities (e.g., *"Program ATMVALID handles daily limits because it imports CPYLIMIT"*).
    - **Evidence**: Specific links (`EvidenceLink`) corroborating or refuting the hypotheses.
    - **Conclusions**: Final statements of capability, rule, or change path.

    ---

    ## 29. Capability Registry & Plugin SDK

    ### Capability Registry
    Instead of hardcoding agents, RELIQ registers reasoning processes as configurations inside a **Capability Registry**.

    ```rust
    pub struct Capability {
        pub id: String,
        pub name: String,
        pub description: String,
        pub agent_target: String,
        pub tools: Vec<String>,
        pub retriever_pipeline: String,
        pub prompt_template: String,
    }
    ```

    This allows developers to deploy new capabilities (e.g., PL/I analyzer, DB2 partition advisor) as config overrides without modifying the core orchestrator.

    ### Plugin SDK
    RELIQ exposes a public SDK enabling third-party teams to write plugins:
    - **Document Adapters**: Connectors for custom corporate Wikis or proprietary ticket systems.
    - **Analysis Engines**: Custom static code parsers (e.g., Natural, Assembler).
    - **Retrieval Providers**: Hooks to enterprise semantic vector search platforms.
    - **Agent Capabilities**: Tailored reasoning loops for specific modernization rules.
    - **Visualization Panels**: Custom UI components rendered within the Investigation Workspace.

    ---

    ## 30. Investigation Templates & Enterprise Governance

    ### Investigation Templates
    To establish standardized practices across development teams, RELIQ includes pre-built templates for new investigations:
    - **Root Cause Analysis (RCA)**: Decomposes production incidents to map code errors to JCL jobs and tickets.
    - **Requirement Impact Assessment**: Maps a new feature request to affected tables, copybooks, and test cases.
    - **Modernization Assessment**: Analyzes a COBOL program's dependency footprint to assess readiness for Java decomposition.
    - **Obsolete Asset Discovery**: Identifies unreferenced copybooks, dead code paragraphs, and orphaned JCL scripts.

    ### Enterprise Governance
    For deployment in Fortune 500 banks running IBM Z, RELIQ supports:
    - **Role-Based Access Control (RBAC)**: Restricts code and document visibility by domain (e.g., only authorized payments developers can investigate payment logic).
    - **PII Classification**: Automatically scans document chunks for PII (personally identifiable information) and redacts it before sending content to external LLM endpoints.
    - **Audit Logging**: Persists an immutable audit log of every query, investigation, export, and SME annotation.
    - **Prompt and Model Logging**: Logs all input context, prompt templates, and LLM responses to a secure, local, read-only enterprise log store for compliance auditing.

    ---

    ## Appendix A — Guiding Principle

    > **The parser produces facts. The AI reasons over those facts. They never mix.**

    This separation is what keeps RELIQ maintainable, testable, and trustworthy at enterprise scale.

    ---

    *RELIQ — Engineering the Future of Legacy Systems*
    *Not an IDE with AI. An Investigation Workspace for understanding enterprise applications.*
    