# ADR 0007: Staged Entity Resolution Pipeline

## Status
Approved

## Context
Enterprise codebases contain varying references to identical components (e.g. program `ATMWITDL` in COBOL, JCL jobs calling `ATM-WITDL-PGM`, Confluence requirement page titled "ATM Cash Withdrawal Limit Rules", and Jira issue `ATM-982`). To build a cohesive knowledge graph, these variations must map to a single canonical entity. Relying on fuzzy matching alone can lead to false positives.

## Decision
We implement a staged **Entity Resolution Pipeline**:
1. **Cleaning**: Trim spaces, strip noise prefixes/suffixes (e.g., `-PGM`, `CBL-`), and standardize casing.
2. **Normalization**: Map hyphenated or padded names to a base identifier.
3. **Canonicalization**: Translate domain terms using synonym dictionaries (e.g., `WITDL` <-> `WITHDRAWAL`).
4. **Resolution Matchers**: Run a priority sequence of matchers:
   - *Exact Match*: Checks if the normalized string matches a known canonical ID.
   - *Synonym Match*: Compares terms using a synonym dictionary.
   - *Alias Match*: Looks up historical aliases mapped by humans.
   - *Fuzzy Match*: Computes string similarity (Levenshtein distance).
   - *Semantic Match* (future): Vector-based embedding similarity.
5. **Confidence Scoring**: Each match produces a structured `Confidence` object containing the score value, the matching method, evidence count, and a text explanation.

## Consequences
- **High Resolution Precision**: Staged checks prioritize deterministic matching over heuristic matching, minimizing resolution errors.
- **Explainable Matches**: The reasoning engine and UI can explain why two distinct terms were resolved to the same entity.
