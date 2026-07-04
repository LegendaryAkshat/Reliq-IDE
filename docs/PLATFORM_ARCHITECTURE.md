# RELIQ Platform Architecture Specification

## High-Level System Diagram

```mermaid
flowchart TD
    K[Knowledge Layer] --> KG[Knowledge Graph]
    KG --> EE[Evidence Engine]
    EE --> RE[Retrieval Engine]
    RE --> PE[Planning Engine]
    PE --> ER[Execution Runtime]
    
    ER --> AR[Agent Registry]
    ER --> AS[Artifact Store]
    
    AR --> SA[Specialist Agents]
    SA --> PB[Prompt Builders]
    PB --> LLM[LLM Providers]
```

## Crate Dependency Graph

```text
infrastructure
 ├─ reliq-config
 ├─ reliq-cache-db
 └─ reliq-core

analysis & knowledge
 ├─ reliq-knowledge
 ├─ reliq-entity-resolution
 ├─ reliq-knowledge-graph
 └─ reliq-workspace

reasoning & retrieval
 ├─ reliq-graph
 ├─ reliq-evidence-engine
 ├─ reliq-ai
 └─ reliq-retrieval

planning & execution
 ├─ reliq-planner
 └─ reliq-agents
```

## Public Contracts Between Phases
- **Knowledge -> Graph**: `KnowledgeSnapshot` containing canonical `Document` and `Entity` objects.
- **Graph -> Evidence**: Deterministic subgraph paths and graph structural queries.
- **Evidence -> Retrieval**: Immutable `RetrievalHit` structs mapped against graph paths and chunks.
- **Retrieval -> Planner**: Deterministic rank-fused `RetrievalContext` (No LLM generation).
- **Planner -> Execution**: Immutable `ExecutionPlan` detailing a topological schedule.
- **Execution -> Consumer**: Immutable `ExecutionResult` containing `ArtifactStore`, `ExecutionManifest`, `RuntimeMetrics`, and `AgentDiagnostics`.

## Architecture Decision Records (ADRs)

### Phase 1-4 (0012-0024)
- **ADR-0012 - ADR-0024**: Enforce strict separation between static parsing, graph generation, evidence tracing, and semantic retrieval. The knowledge graph is the system of record. Evidence must always be traceable. Retrieves and Context Builders operate deterministically without LLMs.

### Phase 5-6 (0025-0032)
- **ADR-0025**: Execution never mutates planning artifacts.
- **ADR-0026**: Prompt building is strictly isolated from runtime and planning.
- **ADR-0027**: All specialist agents are registered through the `AgentRegistry`.
- **ADR-0028**: Only the `ai` crate is authorized to interface with LLMs.
- **ADR-0029**: Cooperative Cancellation - Execution may only terminate at deterministic checkpoints.
- **ADR-0030**: Execution Events - All runtime progress is represented as immutable append-only events.
- **ADR-0031**: Stage Executor Isolation - `StageExecutor` is responsible only for executing a single scheduled stage.
- **ADR-0032**: Execution Result Contract - `ExecutionResult` is the exclusive immutable output of the runtime.

## Determinism Guarantees
- DAGs are strictly accepted; cyclic graphs are rejected.
- Topological sorts break ties using lexicographical order of `NodeId`s for reproducible scheduling.
- Execution plans and contexts are immutable during runtime.
- Runtime hooks execute synchronously.
- Caching implementations (PromptCache, CompletionCache, ArtifactCache) guarantee identical execution behavior given identical `ExecutionPlan` hashes.

## Extension Points
- **Retrievers**: Implement `reliq_retrieval::Retriever` to map specialized domain queries into `RetrievalHit`s.
- **Planners**: Implement custom decompilers/planners by targeting the `reliq_planner::plan::ExecutionPlan` schema.
- **Agents**: Implement `reliq_agents::agent::Agent` to expose specific analytical or transformation capabilities via `AgentCapability`.
- **Providers**: Implement `reliq_ai::provider::LlmProvider` to support new model architectures (e.g. Anthropic, OpenAI, Local).

## Canonical Serialization and Hashing Rules
- **Serialization Strategy**: Use `BTreeMap` for map structures (alphabetical key sorting) and stable order for arrays before serialization.
- **Hashing**: Use SHA-256 for all plan and graph cryptographic identities (`CanonicalHash` abstraction).

## Testing Philosophy
- **Offline Deterministic Testing**: Unit and integration tests must run without external network requests using the `MockProvider`.
- **Property-Based Testing**: Use `proptest` to enforce invariants (e.g., DAG validation, graph structural integrity, cancellation boundaries).

## Versioning Strategy
- Semantic Versioning (SemVer) with explicit tracking of API contract breaks between the Crate layers.
