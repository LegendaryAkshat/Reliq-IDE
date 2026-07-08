# Deployment — Client / Server Split

RELIQ can run as a **single desktop binary** (development default) or as a **thin client + licensed analysis server** (recommended for production and IP protection).

## Modes

| Mode | Desktop | Analysis engine | Use case |
|------|---------|-----------------|----------|
| **full-local** | Tauri with all Rust crates in-process | `reliq_api::dispatch` inside the app | Local development (`npm run tauri dev`) |
| **thin-client** | Tauri UI + terminal + display cache only | Remote HTTP server | Production installers |
| **remote (Settings)** | Same binary as full-local, but `api/client.ts` uses HTTP | `apps/server` (Axum) | Testing server split without rebuilding Tauri |

Cargo feature on `reliq-desktop`:

| Feature | Default | Effect |
|---------|---------|--------|
| `full-local` | yes | Links `reliq-api`, `reliq-ai`, `reliq-estate-engine`, `reliq-workspace` |
| `thin-client` | no | Analysis routes return an error; UI must use a remote server URL |

```bash
# Development (unchanged)
npm run tauri dev

# Thin client binary (no in-process analysis)
npm run desktop:thin

# Licensed analysis server
npm run server:dev
```

## Architecture

```mermaid
flowchart TB
  subgraph client [ThinClient]
    UI[React workspaces]
    Cache[(display-cache SQLite)]
    TN3270[lib3270 terminal]
  end
  subgraph server [ReliqServer]
    HTTP[Axum HTTP]
    Dispatch[reliq_api dispatch]
    Engine[crates: parsers graph ai agents]
  end
  UI -->|HTTPS Bearer JWT| HTTP
  HTTP --> Dispatch --> Engine
  UI --> TN3270
  UI --> Cache
```

### What stays on the client

- React UI, graph **rendering**, Monaco, themes
- TN3270 terminal (local FFI to LPAR)
- Auth token storage, connection settings
- **Display cache** — offline browse of previously synced graph/file snapshots

### What runs on the server

All proprietary analysis and reasoning:

- `cobol-engine`, `jcl-engine`, `estate-engine`, `workspace` indexing
- `graph`, `retrieval`, `evidence-engine`, `ai`, `agents`, `planner`, `memory`
- LLM API keys (never shipped in thin-client builds)

See [Architecture.md](Architecture.md) for the full crate map.

## RELIQ Server (`apps/server`)

HTTP wrapper around `reliq_api::dispatch`. Default bind: `0.0.0.0:8787`.

| Method | Path | Auth | Purpose |
|--------|------|------|---------|
| GET | `/health` | public | Health + AI/RAG summary |
| POST | `/v1/auth/token` | public | Exchange license key for JWT |
| POST | `/v1/auth/validate` | Bearer | Validate token |
| * | `/v1/projects/...` | Bearer* | Same surface as [API.md](API.md) |

\* When `RELIQ_AUTH_REQUIRED=0` (default in dev), all routes are open.

### Environment variables

| Variable | Purpose |
|----------|---------|
| `RELIQ_SERVER_HOST` | Bind host (default `0.0.0.0`) |
| `RELIQ_SERVER_PORT` | Bind port (default `8787`) |
| `RELIQ_AUTH_REQUIRED` | `1` to require JWT on protected routes |
| `RELIQ_JWT_SECRET` | HMAC secret for JWT (min 16 chars) |
| `RELIQ_LICENSE_KEY` | Expected customer license key |
| `RELIQ_TENANT_ID` | Tenant id embedded in tokens (default `default`) |
| `RELIQ_LICENSE_FEATURES` | Comma-separated feature flags (default `indexing,search,chat,agents`) |

### Activate a desktop client

1. Start the server with `RELIQ_JWT_SECRET` and `RELIQ_LICENSE_KEY` set.
2. In the IDE: **Settings → Server**.
3. Enable **Use remote RELIQ Server**, set URL (e.g. `http://localhost:8787`).
4. Enter the license key and click **Exchange license for token**.

Or set `VITE_RELIQ_SERVER_URL` at build time for packaged thin clients.

## Offline behavior (limited)

| Action | Online | Offline |
|--------|--------|---------|
| Browse cached dependency graph | yes | yes (display cache) |
| Open cached file content | yes | yes (if previously synced) |
| Reindex / estate build | server required | blocked |
| Search / chat / agents | server required | blocked |
| TN3270 terminal | yes | yes (direct to LPAR) |

Cache is written automatically after successful graph/file API responses. Tauri commands: `display_cache_put`, `display_cache_get`, `display_cache_list`.

## On-prem packaging

### Docker Compose

```bash
cd deploy/docker
docker compose up --build
```

Files: `deploy/docker/Dockerfile`, `deploy/docker/docker-compose.yml`.

### Helm

```bash
helm install reliq-server deploy/helm/reliq-server \
  --set auth.jwtSecret=your-secret \
  --set auth.licenseKey=customer-key
```

Chart: `deploy/helm/reliq-server/`.

## Production build checklist

1. Build and deploy `reliq-server` (Docker or Helm) in the customer datacenter.
2. Set `RELIQ_AUTH_REQUIRED=1`, `RELIQ_JWT_SECRET`, `RELIQ_LICENSE_KEY`.
3. Build thin client: `cargo build -p reliq-desktop --release --no-default-features --features thin-client`.
4. Set `VITE_RELIQ_SERVER_URL` to the server URL before `npm run tauri build`.
5. Distribute license keys per customer/tenant.

## Related

- [API.md](API.md) — route reference and auth headers
- [Configuration.md](Configuration.md) — all environment variables
- [IPC.md](IPC.md) — Tauri commands (display cache, thin vs full-local)
- [Architecture.md](Architecture.md) — crate responsibilities
