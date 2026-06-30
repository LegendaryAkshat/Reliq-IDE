# Implemented APIs (real Rust backends)

Every endpoint below is wired in `crates/api/src/router.rs` and backed by real engines (not `MockRuntime`).

## Health & registration

| Method | Path | Backend |
|--------|------|---------|
| GET | `/health` | Inline health check |
| POST | `/v1/projects/register` | `reliq-workspace` registration |

## Workspace & files

| Method | Path | Backend |
|--------|------|---------|
| GET | `/v1/projects/{id}/workspace` | `reliq-workspace` + SQLite cache stats |
| GET | `/v1/projects/{id}/tree` | `reliq-workspace` + `ensure_index_cached` |
| GET | `/v1/projects/{id}/file` | `reliq-workspace` file read |
| PUT | `/v1/projects/{id}/file` | `reliq-workspace` file save |
| GET | `/v1/projects/{id}/file/outline` | `reliq-viewer::get_outline_symbols` |
| GET | `/v1/projects/{id}/file/references` | `reliq-workspace::file_references` |
| GET | `/v1/projects/{id}/viewer` | `reliq-viewer` (COBOL/JCL flow graphs) |
| POST | `/v1/projects/{id}/reindex` | `crates/api/src/index_cache.rs` |

## Estate & graph

| Method | Path | Backend |
|--------|------|---------|
| GET | `/v1/projects/{id}/estate/status` | Estate build job + cache |
| POST | `/v1/projects/{id}/estate/build` | `reliq-estate-engine` |
| GET | `/v1/projects/{id}/estate/entry-program` | `pick_entry_program` |
| GET | `/v1/projects/{id}/estate/graph` | Estate snapshot entities/edges |
| GET | `/v1/projects/{id}/entity` | `EstateQueryEngine` |
| GET | `/v1/projects/{id}/dashboard` | Graph + workspace stats |
| GET | `/v1/projects/{id}/dependency/subgraph` | `build_subgraph` |

## Search & intelligence

| Method | Path | Backend |
|--------|------|---------|
| POST | `/v1/projects/{id}/search_business_logic` | `reliq-graph::search_business_logic` |
| POST | `/v1/projects/{id}/find_entry_points` | `reliq-graph::discover_entry_points` |
| POST | `/v1/projects/{id}/impact_analysis` | `reliq-graph::analyze_impact` |
| GET | `/v1/projects/{id}/program/intelligence` | Scoring + graph |
| POST | `/v1/projects/{id}/build_semantic_ir` | `reliq-graph::semantic_ir` |

## Knowledge

| Method | Path | Backend |
|--------|------|---------|
| GET | `/v1/projects/{id}/knowledge/inventory` | Estate inventory |
| GET | `/v1/projects/{id}/knowledge/feedback` | `list_feedback` |
| POST | `/v1/projects/{id}/knowledge/feedback` | `apply_feedback` / `new_feedback` |
| GET | `/v1/projects/{id}/knowledge/neo4j-export` | `export_estate_cypher_script` |

## Chat (graph-aware; OpenAI when configured)

| Method | Path | Backend |
|--------|------|---------|
| POST | `/v1/projects/{id}/chat` | `reliq-ai::chat` |
| POST | `/v1/projects/{id}/chat/stream` | `reliq-ai::chat_stream` (see partial-behavior.md) |

## Datasets explorer (real data)

| Method | Path | Backend |
|--------|------|---------|
| GET | `/v1/projects/{id}/datasets/explorer` | Estate `dataset`/`file` entities + workspace tree |

**Note:** This is **not** the same as top-level `/datasets/*` static routes (see dead-routes.md).

## Frontend client

All of the above are exposed in `apps/desktop/src/api/client.ts` under the `api` object.

## Tests

Smoke coverage: `crates/api/tests/smoke.rs` (health, register, estate build, chat).
