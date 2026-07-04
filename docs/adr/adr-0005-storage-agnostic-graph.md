# ADR 0005: Storage-Agnostic Graph Abstraction Layer

## Status
Approved

## Context
RELIQ runs as a single-binary desktop application on developer workstations (using SQLite locally) but must also support team collaboration in enterprise cloud environments (using PostgreSQL or graph extensions like Apache AGE/Neo4j). High-level reasoning, visualizers, and planners must not be tightly coupled to SQLite query syntax or schema designs.

## Decision
We define a storage-agnostic `GraphStore` trait in the knowledge graph layer. The trait exposes asynchronous operations for basic node/edge persistence and retrieval:
- `insert_node`, `insert_edge`
- `get_node`, `get_edge`
- `delete_node`, `delete_edge`
- `associate_document_chunk`

All SQL queries and database migrations are isolated to concrete backend implementations (e.g. `SqliteGraphStore`), ensuring the core application does not know about the database engine.

## Consequences
- **Portability**: The same backend engine can run locally on SQLite or in a production cluster using PostgreSQL with recursive CTEs.
- **Testability**: We can write unit tests using an in-memory SQLite store or mock structures without hitting a running PostgreSQL or Neo4j server.
