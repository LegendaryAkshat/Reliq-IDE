# Impact Workspace

Blast radius, field impact, dataset lineage, dead code, and clones over the estate graph.

## Purpose

Primary surface for **change intelligence**: given a program, copybook, job, or field, show what is affected, with coverage notes and deep-links to Dependency Explorer and Investigation.

## Layout

- Left: analysis mode tabs (entity impact, field impact, lineage, dead code, clones)
- Center: forms + results tables / banners
- Right: AI card + “Open dependency graph” / “Continue in Investigation”

## API calls

- `POST .../impact_analysis` (and field impact)
- Dataset lineage, dead-code, clones endpoints (see [API.md](../API.md))

## Real / mock

Deterministic graph analysis (real estate edges). Completeness depends on estate build quality.

## Key files

- `apps/desktop/src/workspaces/ImpactWorkspace/index.tsx`
- `crates/graph/src/impact.rs`, `field_impact.rs`

## Gaps

- Result caps (e.g. top 50 affected)
- Dynamic CALL / CICS XCTL not fully attested
- Knowledge Base Impact tab redirects here (golden path) — see [audits](../audits/README.md)

## Related

- [Investigation](investigation.md)
- [Dependency Graph](dependency-graph.md)
- [Product audits](../audits/README.md)
