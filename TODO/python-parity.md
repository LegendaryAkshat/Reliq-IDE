# Python reference parity (`AI_Code_Analyzer`)

Comparison between the Python FastAPI reference and the Reliq Electron Rust backend.

## IDE routes (`AI_Code_Analyzer/api/ide_routes.py`)

| Route | Python | Rust (`router.rs`) | Notes |
|-------|--------|-------------------|-------|
| `POST /v1/projects/register` | ✅ | ✅ | |
| `GET .../workspace` | ✅ | ✅ | Rust adds SQLite cache stats |
| `GET .../tree` | ✅ | ✅ | |
| `GET/PUT .../file` | ✅ | ✅ | |
| `GET .../file/outline` | ✅ | ✅ | |
| `GET .../file/references` | ✅ | ✅ | |
| `POST .../reindex` | ✅ | ✅ | |
| `GET .../estate/status` | ✅ | ✅ | |
| `GET .../estate/entry-program` | ✅ | ✅ | |
| `POST .../estate/build` | ✅ | ✅ | |
| `GET .../viewer` | ✅ | ✅ | |
| `POST .../chat` | ✅ | ✅ | |
| `POST .../chat/stream` | ✅ SSE | ✅ Buffered JSON | See partial-behavior.md |
| `GET .../entity` | ✅ | ✅ | |
| `GET .../estate/graph` | ✅ | ✅ | |
| `GET .../dashboard` | ✅ | ✅ | |
| `GET .../dependency/subgraph` | ✅ | ✅ | |
| `GET .../program/intelligence` | ✅ | ✅ | |
| `GET .../jobs/explorer` | ✅ mock enrich | ✅ mock enrich | Same pattern |
| `GET .../jobs/{id}/spool` | ✅ mock | ✅ mock + file read | Rust can read workspace JCL |
| `POST .../jobs/{id}/rerun` | ✅ mock | ✅ mock | |
| `GET .../datasets/explorer` | ✅ | ✅ | |
| `GET .../connections` | ✅ mock | ✅ mock | |
| `POST .../connections/{id}/connect` | ✅ mock | ✅ mock | |
| `GET .../knowledge/inventory` | ✅ | ✅ | |
| `GET/POST .../knowledge/feedback` | ✅ | ✅ | |
| `GET .../knowledge/neo4j-export` | ✅ | ✅ | |

## Core analyzer routes (`AI_Code_Analyzer/api/server.py`)

| Route | Python | Rust |
|-------|--------|------|
| `POST .../search_business_logic` | ✅ | ✅ |
| `POST .../find_entry_points` | ✅ | ✅ |
| `POST .../impact_analysis` | ✅ | ✅ |
| `POST .../build_semantic_ir` | ✅ | ✅ (no UI caller) |
| `GET /health` | ✅ | ✅ |

## Runtime adapter

| Feature | Python | Rust |
|---------|--------|------|
| `MockRuntimeAdapter` | `api/mock_runtime.py` | `crates/runtime/src/mock.rs` |
| Remote mainframe runtime adapter | `api/runtime_adapter.py` | **Missing** |
| `RELIQ_USE_MAINFRAME_API` (planned) | — | **Missing** |
| `RELIQ_MAINFRAME_API_URL` (planned) | — | **Missing** |

## Terminal

| Aspect | Python IDE | Reliq |
|--------|------------|-------|
| FastAPI `/terminal/*` | Not in ide_routes | `reliq-terminal` simulator in Rust |
| Terminal UI | Mock in `TerminalWorkspace` | Same — mock xterm |
| Splash connect | N/A in AI_Code_Analyzer flow | Reliq-specific `POST /terminal/connect` |

## Authentication

| Aspect | Python | Reliq |
|--------|--------|-------|
| Backend auth | Documented N/A | N/A |
| UI login | AI_Code_Analyzer may differ | Client-only `admin@reliq.ai` |

Reliq adds splash/login not present in AI_Code_Analyzer IDE entry — intentional product difference.

## Summary

- **Analyzer / IDE API surface:** ~100% route parity in Rust.
- **Mainframe operations:** Both use mock runtime; Python has remote mainframe runtime **seam**, Rust does not yet.
- **Streaming chat:** Python SSE vs Rust buffered — behavioral gap.
- **Reliq-only:** Tauri IPC, splash auth, terminal connect on splash, hardware limits, SQLite cache.

**Next parity milestone:** Port remote mainframe runtime adapter behavior to Rust (see mock-apis.md).
