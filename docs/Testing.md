# Testing

How to run tests and CI for Reliq.

## Frontend unit tests

```bash
npm run test
```

Vitest — tests colocated (e.g. `apps/desktop/src/app/app.test.ts`).

## End-to-end

```bash
npm run test:e2e
```

Playwright — `apps/desktop/tests/e2e/`.

## Rust workspace

```bash
cargo test --workspace
cargo clippy --workspace
```

Notable suites:

- `crates/api/tests/smoke.rs` — health, register, estate, chat (in-process dispatch)
- `apps/server/tests/http_smoke.rs` — `GET /health` over HTTP
- `crates/auth` — JWT and license validation (unit tests in `src/`)
- `crates/display-cache` — offline snapshot roundtrip (unit tests in `src/`)
- `crates/agents/tests/` — determinism, reuse, load, reproducibility
- `crates/memory/tests/`
- `crates/cache-db/tests/`

## Live mainframe tests

Set `RELIQ_LIVE_3270=1` for integration tests that hit a real TN3270 endpoint:

- `crates/terminal/tests/mainframe_live.rs`
- `crates/terminal/tests/ispf_flow_debug.rs`

Requires Hercules or accessible LPAR per `.env.example`.

## Server

```bash
npm run server:dev
cargo test -p reliq-server
```

See [Deployment.md](Deployment.md).

## Lint & format

```bash
npm run lint
npm run format
```

Rust: `cargo fmt` before commit (see [Contributing.md](Contributing.md)).

## CI

**File:** `.github/workflows/ci.yml`

Runs on push/PR: frontend build, Rust tests, clippy as configured.

## Manual verification

See [Workflows.md](Workflows.md) checklists. IronBee DevTools browser platform can verify UI on port 1420 when enabled.

## Related

- [API.md](API.md) — smoke test coverage
- [Contributing.md](Contributing.md)
