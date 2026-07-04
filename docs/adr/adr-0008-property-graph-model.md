# ADR 0008: Property Graph Model for Core Graph Representation

## Status
Approved

## Context
Traditional static analysis engines output fixed compiler ORM structures (e.g. `EstateEntity` containing hardcoded source lines and program structures). However, application understanding platforms must ingest non-compiler sources like Jira tickets, Git commits, Confluence wiki pages, and human annotations. Forcing these disparate data sources into a compiler-oriented struct results in API bloat or loss of schema precision.

## Decision
We adopt a native **Property Graph Model** for the core graph representation:
- `GraphNode` carries:
  - `id: NodeId`
  - `labels: Vec<String>` (e.g., `Program`, `JclJob`, `DatabaseTable`, `JiraTicket`, `Requirement`)
  - `properties: HashMap<String, serde_json::Value>` (arbitrary key-value attributes)
  - `provenance: Provenance`
  - `version: u32`
- `GraphEdge` carries:
  - `id: EdgeId`
  - `source: NodeId`
  - `target: NodeId`
  - `edge_type: String` (e.g., `CALLS`, `WRITES_TO`, `REFERENCES`, `CORRELATES_WITH`)
  - `properties: HashMap<String, serde_json::Value>`
  - `confidence: Confidence`
  - `provenance: Provenance`

## Consequences
- **Storage Compatibility**: Easily serializes into local relational SQLite schemas or enterprise graph backends (Neo4j, Apache AGE).
- **Infinite Extensibility**: New types of nodes (e.g. `ProductionAlert`) can be registered and attached with custom properties without modifying Rust struct layouts.
