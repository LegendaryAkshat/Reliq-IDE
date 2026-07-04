# ADR 0009: Separation of Traversal Engine from Persistence

## Status
Approved

## Context
High-level analysis planners and user interfaces frequently execute graph algorithms like Shortest Path, strongly connected components (SCC), cycle detection, and topological sorting. Hardcoding these traversal algorithms inside the database storage module (e.g. SQLite Store) results in duplicate code for alternative backends (Postgres, Neo4j) and limits performance optimizations.

## Decision
We decouple graph persistence from graph traversal:
- `GraphStore` / `GraphSession` traits are restricted to basic CRUD operations and adjacency retrievals.
- Traversal algorithms are defined in a separate `TraversalEngine` which takes a `TraversalRequest` (strategy, direction, filters, and depth) and operates on a generic `GraphStore` or memory-loaded graph indices.
- Complex structural analysis algorithms (cycle detection, SCC, dominance) are isolated to a dedicated `reliq-graph-algorithms` crate.

## Consequences
- **Code Reuse**: Traversal logic remains identical regardless of whether SQLite, Postgres, or an in-memory test graph is active.
- **Explainability**: Planners can specify custom filters and strategies by passing declarative `TraversalRequest` parameters rather than executing raw SQL.
