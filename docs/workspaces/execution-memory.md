# Execution Memory Workspace

**ID:** `execution-memory`  
**File:** `workspaces/ExecutionMemoryWorkspace/index.tsx`

## Purpose

Agent execution memory UI: reuse metrics, run history, searchable artifacts, facts overview.

## Layout

- Metric cards for reuse rate
- Runs table + artifact browser
- Settings link for memory clear

## API calls

| Method | Path | Status |
|--------|------|--------|
| `memoryStatus` | `GET .../memory/status` | Implemented |
| `memoryMetrics` | `GET .../memory/metrics` | Implemented |
| `memoryRuns` | `GET .../memory/runs` | Implemented |
| `memoryArtifacts` | `GET .../memory/artifacts` | Implemented |

## Real vs mock

Backed by `crates/memory` SQLite store and agent runtime fingerprints.

## Related

[investigation.md](investigation.md), [settings.md](settings.md), [PLATFORM_ARCHITECTURE.md](../PLATFORM_ARCHITECTURE.md)

## Gaps

None for local agent runs.
