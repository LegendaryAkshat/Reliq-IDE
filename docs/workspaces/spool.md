# Spool Viewer Workspace

**ID:** `spool`  
**File:** `workspaces/SpoolViewer/index.tsx`

## Purpose

Inspect JCL/SYSOUT for a job selected in Job Explorer (`selectedJobId` in store).

## Layout

- Section list (DD names)
- Full text `<pre>` with `bg-log-panel` token styling

## API calls

| Method | Path | Status |
|--------|------|--------|
| `jobSpool` | `GET .../jobs/{jobId}/spool` | Partial / mock footer |

## Real vs mock

Spool content often simulated unless mainframe runtime adapter connected.

## Related

[jobs.md](jobs.md)

## Gaps

Live spool from host — deferred mainframe integration.
