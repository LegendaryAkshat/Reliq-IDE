# Partial & degraded behavior

Endpoints that are **implemented** but behave differently from production expectations or the Python reference.

## Chat stream — buffered, not true streaming

| Layer | Behavior |
|-------|----------|
| Python IDE | SSE-style stream from FastAPI |
| Rust + Tauri | `handle_chat_stream` collects all tokens into `events[]`, returns one JSON payload |
| Frontend | `client.ts` `chatStream` async generator iterates `res.events` |

**Files:**

- `crates/api/src/router.rs` — `handle_chat_stream`
- `apps/desktop/src/api/client.ts` — `chatStream`

### TODO

- Emit Tauri events (`app.emit`) per token from Rust, or
- Use Tauri channel/streaming IPC so UI updates incrementally.

---

## Chat without OpenAI key

| Mode | Behavior |
|------|----------|
| `POST .../chat` | Deterministic graph Q&A via `reliq-ai::orchestrator` fallback |
| `POST .../chat/stream` | Single token: *"Set OPENAI_KEY or OPENAI_API_KEY in .env for AI answers."* then `done: true` |

**Config:** `OPENAI_KEY` or `OPENAI_API_KEY` (`crates/ai/src/config.rs`).

### TODO

- Stream graph fallback word-by-word (same as full answer path when key missing).
- Surface key status in Settings workspace (not read-only placeholder only).

---

## RAG / vector index

| Requirement | Detail |
|-------------|--------|
| Pre-build | Vector index built during estate build when `OPENAI_KEY` is set |
| No inline build on first chat | Chat does not build index on demand |
| Missing index message | Orchestrator mentions POST `/estate/build` + `OPENAI_KEY` |

**Files:** `crates/ai/src/orchestrator.rs`, `crates/ai/src/index_builder.rs`, `crates/ai/src/vector_store.rs`

### TODO

- Optional background RAG build after estate completes.
- Clear UI indicator: “RAG ready” vs “graph-only chat”.

---

## Estate build — async job state

Build runs in background (`start_estate_build`, `get_build_job`). UI polls `estateStatus`.

### Known limitations

- Large estates on low-end hardware: caps via `hardware_limits()` in `crates/config/src/hardware.rs`.
- Build errors surface in `build_error` on status endpoint.

No separate TODO unless adding cancel/retry endpoints.

---

## Jobs explorer — hybrid real + mock

| Source | Data |
|--------|------|
| Estate | Real `jcl_job` entities |
| `MockRuntime::enrich_job` | Synthetic JES metadata |
| Fallback | `PAYRUN042` when no JCL jobs in estate |

Users may see fake job status/RC even when JCL structure is real.

### TODO

- When mainframe runtime exists: enrich from JES, not hash-based mock.
- Remove or label `PAYRUN042` fallback in UI when estate is empty.

---

## File references & impact

Implemented in Rust; quality depends on estate completeness. Not mock — but parity with Python may differ on edge cases (copybooks, PROC expansion). Track via integration tests against `AI_Code_Analyzer` fixtures if needed.
