# Audit 2 — Outcome & Customer Journey

> **Date:** July 2026  
> **Lens:** Can Reliq make a real change request finish faster — with confidence?  
> **Not:** Feature checklist.  
> **Caveat:** Named interview transcripts are not in-repo; personas map to discovery themes.

## Executive summary

Feature completeness ≠ customer outcomes.

| Question | Answer |
|----------|--------|
| Can Reliq help on graph-shaped COBOL/JCL tickets? | **Yes**, when estate is indexed |
| Can it turn **3 days → 2 hours** for an HSBC loan-validation ticket with change-board confidence? | **Not reliably yet** |
| Defensible claim today | Graph-discoverable investigation often collapses from **half a day → under an hour** on a healthy estate |

| Lens | Score |
|------|------:|
| Outcome / journey readiness | **~48 / 100** |

---

## Positioning

Not another IDE.  
**Enterprise knowledge graph + AI investigation for legacy change** — later sharpened to **change intelligence platform** (see [PMF audit](03-pmf-audit.md)).

---

## Customer journey simulation

### Scenario

Senior COBOL engineer. Ticket: **Add a validation rule to loan approval.** Tools: Reliq only. Estate already indexed (CardDemo-class / loan-like).

| Step | Action | Outcome today | Est. time | Pass? | Failure mode |
|------|--------|---------------|-----------|-------|--------------|
| 0 | Login → project → estate ready | Must build estate first | 5–30+ min once | ⚠️ | Incomplete Endevor mirror |
| 1 | Find program (Search / Investigation / Entry Points) | Usually finds candidates | 5–15 min | ✅ | Ambiguous ranking |
| 2 | Dependency Explorer | Visual deps + inspector | 10–20 min | ✅ | Dynamic CALL / XCTL |
| 3 | Business rules (Investigation / BR agent) | Conditions + evidence | 15–40 min | ⚠️ | Not exhaustive; WHY weak |
| 4 | DB2 tables | Heuristic table edges | 10–20 min | ⚠️ | Not live catalog |
| 5 | Batch jobs | Impact / Job Explorer | 10–15 min | ✅ | Not live scheduler |
| 6 | APIs / online | Occasional CICS WEB entities | 5–20 min | ❌→⚠️ | No E2E TRAN path |
| 7 | WHY logic exists | Heuristic + LLM purpose | 5–10 min | ❌ | No intent reconstruction |
| 8 | Blast radius (Impact / NL impact) | Multi-hop + coverage note | 10–25 min | ✅ | Cap 50; completeness soft |
| 9 | Safe change confidence | test_recommendations + citations | 10 min | ⚠️ | Not change-board grade |
| 10 | Export dossier | Investigation Export .md | 2 min | ✅ | MD only |
| 11 | Implement | Editor | — | N/A | Investigation-first product |

### Journey scorecard

| Question | Score (0–5) |
|----------|------------:|
| Locate program? | 4 |
| Understand business rules? | 3 |
| Downstream dependencies? | 4 |
| DB2 tables? | 2 |
| Batch jobs? | 4 |
| APIs? | 1 |
| WHY logic exists? | 1 |
| Confident blast radius? | 3 |
| Implement safely? | 2 |
| **End-to-end ticket readiness** | **~2.7 / 5** |

---

## Time comparison (honest)

| Workflow | Without Reliq | With Reliq (estate ready) | Cold / incomplete estate |
|----------|-------------:|--------------------------:|-------------------------:|
| Find program | 1–3 h | 10–20 min | Build + risk |
| Deps / impact | 3–8 h | 20–45 min | Untrustworthy |
| Business rules | 2–6 h | 20–45 min | Gaps |
| Docs / tribal | 1–4 h | 15–30 min (weak) | Still SME |
| **Total investigation** | **~1–3 days** | **~1.5–3 hours** | **Not 5×** |

**Say this:** On indexed COBOL/JCL estates, Reliq typically collapses *graph-discoverable* investigation (search → impact → jobs → evidence) from half a day to under an hour.

**Don’t say this yet:** Any bank ticket, any subsystem, junior replaces SME.

---

## Discovery problem coverage (personas)

| Problem theme | Coverage | Missing | Remaining work |
|---------------|----------:|---------|----------------|
| Investigation > coding | **85%** | Completeness trust | Attest scanned edges |
| Confidence before production change | **70%** | Regulatory; dynamic callers | Honest coverage + test pack |
| Business rules buried in code | **65%** | COPY REPLACING; inventory | Estate-wide rule index |
| Cross-system APIs | **25%** | API / CICS E2E | TRAN→program→data |
| Batch jobs / schedule | **75%** graph / **30%** ops | Live JES | Gateway or drop Live badge |
| File lifecycle | **45%** | Narrative product | Dataset lifecycle UX |
| Hidden dependencies | **30%** | Runtime/config | Dynamic CALL/XCTL/scheduler |
| Docs missing/outdated | **20%** | Auto-doc; stale detect | Later |
| Tribal knowledge | **35%** | SME agent | Annotations + ticket fusion |
| New hire ramp | **50%** | Curriculum | Guided playbooks |

---

## ROI sketch (investor-grade, caveated)

### Manual baseline (medium change)

| Activity | Hours |
|----------|------:|
| Find program | 2 |
| Dependency tracing | 4 |
| Business rules | 3 |
| Impact | 5 |
| Docs / SME | 2 |
| **Total** | **16** |

### Reliq (estate ready)

| Activity | Minutes |
|----------|--------:|
| Program search | 10 |
| Impact | 20 |
| Dependencies | 15 |
| Business rules | 25 |
| Jobs / files | 15 |
| Export | 10 |
| **Total** | **~95 (~1.6 h)** |

Rough: **~14 h saved / ticket** on that slice; at $150/h ≈ **$2.1k / ticket**. Assumes indexed estate; excludes incomplete estates, CICS-heavy tickets, regulatory review, coding time.

---

## SME replacement?

| Role | Without | With Reliq | Note |
|------|---------|------------|------|
| Junior | Needs SME | Can navigate + draft impact | ~55–65% for *investigation*, not sign-off |
| Mid | Days of archaeology | Hours | Still validates online/dynamic gaps |
| Senior SME | Tribal graph | Faster validation + teaching | **Amplifies, does not replace** |

---

## Zero-trust / hallucination surfaces

| Surface | Prove? | Cite? | “I don’t know”? | Risk |
|---------|--------|-------|-----------------|------|
| Impact BFS | Yes | Paths/files | Coverage notes | Medium if edges incomplete |
| AnswerBlocks + claim verifier | Yes | Yes | Evidence-or-silence | Low–medium |
| LLM narrative | Only if constrained | Should | Silence path | High if bypassed |
| Explain purpose / name heuristics | Weak | Patterns | Often invents WHY | **High** |
| Mock JES / Live badge | — | — | Misleads | Trust toxin |
| Decorative AICard confidence % | No | — | Misleading | Fix or compute |
| Federated search stub | No | — | Single project | Honesty gap |

---

## Product story (workflow)

```
Ticket → Open Reliq (indexed estate)
  → Search / Entry Points → program
  → Investigation + Rules → evidence
  → Impact → blast radius + jobs + coverage
  → Dependency graph → validate
  → Export dossier → change record
  → Engineer codes
  → Confidence: higher on static graph; SME still for dynamic/online/regulatory
```

---

## Related

- [Feature audit](01-feature-audit.md)
- [PMF audit](03-pmf-audit.md)
- [Audits index](README.md)
