# Audit 1 — Feature & Customer-Problem Coverage

> **Date:** July 2026  
> **Method:** Codebase + graphify evidence only. Claims without files are **Missing**.  
> **Lens:** Principal architect / mainframe SME / product — *does Reliq solve discovery pains?*  
> **Not:** Code-quality review.

## Executive summary

Reliq is a **credible COBOL/JCL estate-understanding product**, not a general coding Copilot. Shipping strengths:

- Deterministic **estate graph** (programs, copybooks, JCL, tables, files, middleware heuristics)
- **Impact / blast radius** with coverage notes
- **Investigation** chat with AnswerBlocks + claim verification + evidence-or-silence
- Interactive **Dependency Explorer**

It does **not** yet fully solve: completeness trust (dynamic CALL / CICS XCTL / scheduler), WHY/intent, E2E transaction paths, regulatory mapping, IBM i/RPG, multi-repo federation, or production IdP/RBAC.

| Verdict | Score |
|--------|------:|
| Overall (customer-problem fit × ship quality) | **53 / 100** |
| Bank daily-driver readiness | Not yet |

---

## Scoring key

| Score | Meaning |
|------:|---------|
| 0 | Missing |
| 1 | Prototype |
| 2 | Basic |
| 3 | Good |
| 4 | Production-ready (for scoped use) |
| 5 | Best-in-class |

---

## Feature coverage matrix (50 discovery capabilities)

| # | Capability | Score | Status | Key evidence | Gap |
|---|------------|------:|--------|--------------|-----|
| 1 | Business rules in code | 3 | Partial | `cobol-engine/.../business_rules.rs`, `BusinessRuleExtractionAgent`, Investigation rules path | No rules inventory workspace |
| 2 | WHY code exists | 1 | Heuristic | `business_purpose_for` / Explain `purpose` | No ticket/git intent reconstruction |
| 3 | Program dependencies | 4 | Fully | `CALLS`, `dependencies_of`/`dependents_of`, Dependency Explorer | Dynamic CALL unresolved |
| 4 | Copybooks | 4 | Fully | `USES_COPYBOOK`, `used_by.rs`, field impact | `COPY REPLACING` warned not expanded |
| 5 | DB2 tables | 2 | Partial | SQL → `READS_TABLE`; middleware DB2 columns | No live catalog |
| 6 | VSAM | 2 | Partial | IDCAMS / file I/O; Dataset Explorer | Weak FD↔VSAM link |
| 7 | APIs | 1 | Stub/partial | CICS WEB → `rest_endpoint` | No API lineage product |
| 8 | Batch jobs | 4 | Fully | JCL engine, Job Explorer, `jobs_for_program` | Live JES often mock |
| 9 | JCL | 4 | Fully | `jcl-engine`, JclFlowView, PROC warnings | — |
| 10 | E2E transaction flow | 1 | Missing as product | CSD `cics_transaction` entities | No TRAN→program→data tracer |
| 11 | E2E data flow | 2 | Partial | `program_data_flow`, `FEEDS_INTO`, NodeInspector | No estate-wide canvas |
| 12 | Impact analysis | 4 | Fully | `analyze_impact`, ImpactWorkspace, chat `try_impact_answer` | Cap 50 artifacts |
| 13 | Blast radius | 4 | Fully | Same + coverage_note | Frontier cut beyond radius |
| 14 | Downstream consumers | 4 | Fully | `dependents_of`, dataset consumers | — |
| 15 | Upstream producers | 4 | Fully | `dependencies_of`, dataset producers | — |
| 16 | Cross-system deps | 2 | Partial | middleware adapters | Heuristic only |
| 17 | Hidden dependencies | 1 | Partial | `hidden_neighbor_count`, dynamic CALL warn | Not true discovery |
| 18 | Missing documentation | 1 | Partial | SME notes, overview | No gap detector |
| 19 | Outdated documentation | 0 | Missing | — | No staleness vs source |
| 20 | Auto documentation | 1 | Prototype | Explain JSON; investigation MD export | No wiki writer |
| 21 | Tribal / senior knowledge | 2 | Partial | SME annotations, KB feedback | No SME agent |
| 22 | Plain-English logic | 3 | Good | Orchestrator + AnswerBlocks + Explain | Quality ∝ estate + LLM |
| 23 | Root cause | 1 | Library-only | `RootCauseAnalysisAgent` | Not wired in Investigation UI |
| 24 | Find program to modify | 4 | Fully | `search_business_logic`, Entry Points | — |
| 25 | Affected modules | 4 | Fully | Impact + field impact | Truncation on huge radii |
| 26 | Scheduled jobs | 3 | Good (graph) | `jcl_job`, Job Explorer | Scheduler/JES truth weak |
| 27 | File lifecycle | 2 | Partial | JCL DISP + dataset lineage | No narrative product |
| 28 | External integrations | 2 | Partial | MQ/CICS/IMS/DB2; Jira/Confluence env | Not default RAG |
| 29 | Business workflows | 2 | Partial | Flow views; Explain processes | No reconstructor agent |
| 30 | Regulatory logic | 0 | Missing | ADR provenance only | No SOX/PCI classifier |
| 31 | Explain to new developers | 3 | Good | Explain + Investigation + graph | No onboarding curriculum |
| 32 | Visual dependency graph | 4 | Fully | `GraphEngine.tsx`, DependencyExplorer | `max_nodes` caps |
| 33 | Interactive architecture | 3 | Good | Swimlanes, lenses | — |
| 34 | Call graph | 3 | Good | `CALLS` lens | Multi-rel by default |
| 35 | Database lineage | 2 | Partial | Table usage edges | No column-lineage UI |
| 36 | API lineage | 1 | Stub | `EXPOSES` only | — |
| 37 | Job lineage | 4 | Fully | `lineage.rs`, Impact lineage tab | Strongest lineage area |
| 38 | Enterprise search | 2 | Partial + stub | SearchWorkspace; federated `"federation planned"` | Single-project |
| 39 | Answer confidence score | 2 | Partial | Block scores; decorative AICard % | No unified chat confidence |
| 40 | Citations / evidence | 4 | Fully | AnswerBlocks, `claim_verifier`, estate_evidence | — |
| 41 | Explain WHY answer generated | 3 | Good | Evidence trail + unverifiable flags | No ranking explain UI |
| 42 | AI onboarding | 1 | Prototype | Overview, demo tour | — |
| 43 | Investigation workspace | 4 | Fully | InvestigationWorkspace, CRUD/export | HTTP stream buffered |
| 44 | Safe change recommendations | 2 | Partial | Impact `test_recommendations` | No change simulation |
| 45 | Confidence before coding | 3 | Good | Impact + evidence + coverage | Completeness soft |
| 46 | Reduce investigation time | 3 | Good (intent) | Golden path Inv→Impact→Dep | Unmeasured |
| 47 | Unfamiliar systems | 3 | Good | Graph + search + explain | Needs estate build |
| 48 | Enterprise-scale repos | 2 | Partial | CacheDb, hardware tiers | Uncached analyze serial |
| 49 | Millions of LOC | 2 | Unproven | Caps + cache | No published proof |
| 50 | Enterprise security | 2 | Partial | Docker/Helm, JWT/license | OIDC/RBAC stubs |

---

## Customer problem themes

| Theme | Coverage | Reality |
|-------|----------|---------|
| What depends on X / what breaks? | High | Impact + graph are the product |
| Where is the business rule? | Medium | Extract + search |
| Why was this written? | Low | Heuristics |
| Trace DB2/VSAM/API/CICS | Medium-low | COBOL/JCL strong; middleware heuristic |
| E2E online transaction | Low | Missing dedicated flow |
| Docs & tribal knowledge | Low–medium | Annotations exist |
| Trust the AI | Medium–high | Citations + silence — differentiator |
| Bank enterprise (SSO, scale, IBM i) | Low | Packaging yes; IdP/RPG/federation no |

---

## Competitive snapshot

| Area | Copilot / Claude / Cursor / Q / watsonx | AWS Transform | ADDI-class | Reliq |
|------|------------------------------------------|---------------|------------|-------|
| Autocomplete | Better | — | — | Weaker — don’t compete |
| Estate graph + impact | Weak | Migration-focused | Strong | **Wedge** |
| Evidence-or-silence chat | Weak | — | Weak | **Differentiator** |
| Job lineage | Weak | Limited | Strong | Good |
| Live JES / ops | — | — | Strong | Weaker (mock default) |
| Enterprise IdP | Mature | Mature | Mature | Weaker |

**Meaningful differentiators:** estate impact + graph, citations/claim verify/silence, investigation dossier.  
**Parity traps:** visual graph alone, “AI explains COBOL,” Docker deploy.

---

## Debt / stubs (diligence)

| Item | Evidence |
|------|----------|
| OIDC stub | `crates/auth` — env presence, not IdP validation |
| RBAC stub | `crates/auth/src/rbac.rs` |
| Federated search stub | `router.rs` `"federation planned"` |
| Mock JES default | `runtime/mock.rs` |
| Compile trust-hidden | `workspaces/index.tsx` |
| Agents UI subset | Investigation: explain + business_rules mainly |
| Blueprint-only agents | Intent / Doc search / Process in docs only |

---

## Highest priority improvements (investigation ROI)

1. Completeness / coverage honesty (dynamic CALL, CICS, “not scanned”)
2. Keep evidence-or-silence + impact NL as default habit
3. TRAN→program→data + richer DB lineage UI
4. Honest JES/Live labeling
5. Real OIDC or crisp air-gapped auth story
6. Scale benchmark

---

## Related

- [Outcome audit](02-outcome-audit.md)
- [PMF audit](03-pmf-audit.md)
- [Audits index](README.md)
