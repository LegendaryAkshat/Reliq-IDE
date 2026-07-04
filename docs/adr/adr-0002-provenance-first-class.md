# ADR 0002: First-Class Provenance Tracking

## Status
Approved

## Context
Fortune 500 financial institutions operating mainframe systems are heavily regulated (e.g. SOC2, PCI-DSS, internal compliance audits). Every piece of knowledge extracted by the platform (rules, dependencies, tickets) must be traceable back to its exact origin (code line, Confluence page, incident report) and the specific tool version (static parser release, prompt hash, LLM version) that generated it.

## Decision
We establish a core `Provenance` struct in `crates/knowledge/src/provenance.rs` and require that **every** knowledge chunk, business rule, annotation, and metadata edge carry this provenance data. 

The structure tracks:
- Unique source origin (`source_system`, `source_identifier`).
- Document body SHA-256 `checksum` (to detect and handle duplicate/stale syncs).
- Tooling chain telemetry (`parser_version`, `llm_model`, `prompt_version`, `embedding_model`).
- Validation state tracking (`human_validation` status and signature).

## Consequences
- **Traceability**: Users can inspect any business rule or dependency and immediately jump to the source file and line.
- **Auditability**: Compliance teams can verify the model and prompt configuration used to infer intent.
- **Deduplication**: Hashing-based checks prevent importing the same documents multiple times across adapters.
