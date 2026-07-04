  # RELIQ — Product & Architecture Rules

  This document outlines the core architectural constraints, product philosophy, and engineering rules for developers and AI agents working on the RELIQ platform.

  ---

  ## 1. Mission & Philosophy

  RELIQ exists to reduce the time required to understand enterprise applications while increasing confidence in software changes.

  * **Understanding precedes modification.**
  * **Evidence precedes reasoning.**
  * **Reasoning precedes implementation.**

  ### Core Philosophy
  - RELIQ is an **Application Understanding Platform**, NOT an AI coding assistant.
  - Never optimize for code generation. Optimize for understanding.
  - The AI should think like the best senior developer on the team.
  - Whenever possible, the AI must answer **WHY** before **HOW**.
  - Never hide uncertainty. Display **confidence scores**.

  ---

  ## 2. Architecture Principles

  - **The parser produces facts. The AI reasons over those facts. They never mix.**
  - The COBOL/JCL/PL/I static parsers must NEVER call an LLM or make external network requests.
  - AI orchestration and reasoning live in the `ai/`, `agents/`, and `planner/` crates — never in parsing, graph, or workspace crates.
  - The system is organized into a clean dependency hierarchy: 
    `Infrastructure` → `Analysis` → `Knowledge` → `Reasoning` → `Investigations` → `IDE`.
  - Each layer depends only on layers below it.

  ---

  ## 3. UI Paradigm & Interaction Model

  - **The Investigation Workspace is the primary experience.** Notebook-style investigations serve as the primary interface.
  - The IDE remains a first-class editing environment that developers can transition into seamlessly once sufficient understanding has been established (via the bottom panel or file explorer).
  - **Investigation First**: Every user interaction should produce a reusable investigation artifact whenever practical.
  - Investigations are persistent knowledge assets that can be annotated, shared, versioned, and revisited. Chats are transient; investigations are permanent.

  ---

  ## 4. Knowledge Graph & Database

  - **Storage-Agnostic Graph Layer**: SQLite is the primary local graph store. PostgreSQL is the primary enterprise data store. The graph database schema and access queries are mediated by a storage-agnostic abstraction layer (in the `graph` and `cache-db` crates). This allows alternative graph backends (e.g., Apache AGE or Neo4j) to be integrated in the future without changing higher-level reasoning or application services.
  - **Graph Integrity**: The knowledge graph is the system of record for relationships. LLMs never invent graph relationships. Relationships are derived from deterministic analysis or explicitly supported by evidence.

  ---

  ## 5. LLM & Reasoning Strategy

  - **Abstraction Layer**: The LLM provider is abstracted behind the `ai` crate. OpenAI is the default implementation for the current phase, but the architecture must allow future providers without changes to higher layers.
  - **Modular Specialist Agents**: RELIQ uses a modular set of specialist agents, each with dedicated prompts, tools, and retrieval strategies. New agents can be added to the platform without changing the orchestration or planning architecture.
  - **Evidence-Based Reasoning**: Evidence is a first-class object. Every generated conclusion must reference one or more EvidenceLinks. Evidence must always be traceable back to its origin (source code, requirements, design documents, tickets, SME annotations, historical changes, production incidents, or database schemas).
  - **Authoritative Precedence**: Authoritative enterprise sources (requirements, approved documentation, SME annotations, and validated policies) take precedence over LLM inference.

  ---

  ## 6. Business Rule Extraction

  - **Hybrid Extraction**: The extraction pipeline follows an AST-first extraction (deterministic) + LLM enrichment strategy. The static parser identifies candidate paragraphs with business logic signatures, and the LLM interprets the business intent.
  - **No Hallucination**: Never hallucinate business intent. If documentation exists, prefer it. If not, state clearly that it does not exist.

  ---

  ## 7. Domain Model Layer

  - **Hierarchy Pattern**: A dedicated Domain Model layer sits between the Knowledge Graph and the Reasoning layer (`Parser` → `Graph` → `Domain Model` → `Reasoning` → `UI`).
  - **Domain Entities**: Application, Business Capability, Business Process, Subsystem, Service, Component, Module, and Transaction are defined as first-class, structured schema objects.

  ---

  ## 8. Entity Resolution

  - **Canonical Aliasing**: The platform must run an Entity Resolution service that standardizes representations (e.g. cleaning hyphens, strips noise, synonym matching) to map varying identifiers from Jira, Confluence, COBOL, and SME annotations to a single canonical entity.

  ---

  ## 9. Versioning & Event Sourcing

  - **Event Sourcing**: Code base, document, and annotation modifications are persisted as an append-only event log.
  - **Immutable Snapshots**: Investigations must reference immutable `KnowledgeSnapshot` versions of the graph and document indices to ensure analysis results remain reproducible over time.

  ---

  ## 10. Provenance

  - **Audit Metadata**: Every database record, entity, relationship edge, document chunk, and business rule must capture provenance data: `created_by`, `created_at`, `method`, `parser_version`, `llm_model`, `prompt_version`, `embedding_model`, and `human_validation` status.

  ---

  ## 11. Retrieval & Reasoning Separation

  - **Decoupled Architecture**: Strictly separate retrieval logic from prompt reasoning (`Retriever` → `Context Builder` → `Reasoner`).
  - **Retriever Isolation**: Retrievers and Context Builders map queries to rank-fused (RRF) JSON context without LLM involvement, ensuring the Reasoner loop runs purely on structured text context.

  ---

  ## 12. Observability & Memory

  - **Planner Memory**: The Planner must query past investigations to reuse sub-tasks, reasoning chains, and subgraphs.
  - **Observation Layer**: Specialist agents must write out their reasoning processes using a standardized scientific loop: `Question` → `Observations` → `Hypotheses` → `Evidence` → `Conclusions`.

  ---

  ## 13. Capability Registry & Plugin SDK

  - **Capability Registry**: Capabilities (agents, prompts, retrievers, tools) are registered as configurations instead of hardcoded orchestrator bindings.
  - **Plugin SDK**: The platform exposes interfaces for adapters, engines, retrievers, visuals, and agent capabilities to support third-party extensibility.

  ---

  ## 14. Governance & Templates

  - **Investigation Templates**: Teams must start investigations from pre-built templates (RCA, Requirement Impact, Modernization, Obsolete Assets).
  - **Compliance Guardrails**: The enterprise deployment must support Role-Based Access Control (RBAC), automatic PII classification/redaction in prompts, query audit logging, and local model context retention.
