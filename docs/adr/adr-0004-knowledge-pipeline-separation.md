# ADR 0004: Pipeline Separation of Ingestion, Processing, and Representation

## Status
Approved

## Context
In early iterations, document loading, text cleaning, metadata parsing, and chunking were coupled inside individual import modules. This structure leads to code duplication (e.g. implementing markdown parsing and token slicing multiple times for local files, Git PR logs, and Confluence wiki responses) and limits testability.

## Decision
We decouple the document ingestion pipeline into three isolated crates:
1. `reliq-document-ingestion`: Responsible **only** for crawling, connecting, and fetching raw document blobs from external sources.
2. `reliq-document-processing`: Centralizes **all** text normalization (whitespace/line cleanup), frontmatter parsing, sliding-window chunking, and keyword matching.
3. `reliq-knowledge`: Contains the core data models, strongly typed IDs, and snapshot types with no active logic dependencies.

## Consequences
- **Extensibility**: Third parties can write custom adapters by implementing `DocumentAdapter` without needing to duplicate text cleaning or chunking logic.
- **Maintainability**: Modifying token overlap bounds or normalizer heuristics is isolated to `reliq-document-processing`, requiring no code changes in adapters or database logic.
- **Testability**: Processors can be unit-tested using simple markdown strings without simulating disk scans or network endpoints.
