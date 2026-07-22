# Audit 3 — PMF & Commercial Diligence

> **Date:** July 2026  
> **Lens:** CTO / enterprise architect / YC partner — *why would someone pay?*  
> **Not:** Feature or journey completeness alone.

## Executive summary

| Question | Answer |
|----------|--------|
| Why buy Reliq? | Every medium change costs **days of investigation**; buy attested blast radius + cited evidence |
| vs watsonx Code Assistant? | They sell **code acceleration**; we sell **change safety / investigation** — different budgets |
| vs AWS Transform? | They sell **migration projects**; we sell **daily BAU maintenance habit** |
| vs IBM ADDI? | Closest peer — **complement now**; displace only with completeness + habit + ROI |
| Who writes the check? | **Director / VP Application Maintenance** — not the developer |
| Paid pilot today (CTO)? | **No** — gated POV yes after trust/SSO/completeness |
| $10B potential? | Only as **change intelligence category**, not as IDE |
| Seibel fund? | **Conditional Yes** on category clarity + pilot proof |

---

## Positioning (lock this)

### Wrong

- AI IDE for COBOL  
- Enterprise knowledge graph (tech-first)  
- Another Copilot  

### Right

> **Reliq is the investigation and change intelligence platform for legacy enterprise systems.**

Banks buy: less production risk, faster delivery, compliance, auditability — not graphs or LLMs.

### Purchase thesis (workflow replacement)

> We buy Reliq so every change ticket starts with an **attested blast radius** and **cited evidence**, not a spreadsheet and a phone call to the SME.

### YC / website pitch (pain-first)

> Every change to a legacy banking system starts with days of manual investigation because nobody fully understands the software anymore. We're building the change intelligence platform that automatically reconstructs that knowledge, proves what will be affected, and gives engineers evidence-backed confidence before they modify production systems.

---

## 1. Why would HSBC buy Reliq?

| Pain | Budget language |
|------|-----------------|
| Missed caller → incident | Operational risk / change failure rate |
| SME bottleneck | Capacity / key-person risk |
| Slow ticket → dev | Cost per change / backlog aging |
| Audit “what did you check?” | Evidence pack for change board |

Recurring BAU cost — not a one-off migration project.

---

## 2. Why not IBM watsonx Code Assistant?

| | watsonx | Reliq |
|--|---------|-------|
| Job | Write / translate / modernize code | Prevent breaking production *before* coding |
| Budget | AI developer productivity | Application understanding / change risk |
| Cadence | Coding session | Every maintenance ticket |

**Lose** if pitched as better Copilot for COBOL.  
**Win** if pitched as the layer under every change request. Often **both** can coexist.

---

## 3. Why not AWS Transform?

| | Transform | Reliq |
|--|-----------|-------|
| Job | Migrate / modernize | Keep estate running safely every week |
| Buyer | Cloud / migration program | App owner / maintenance org |
| Duration | Project (12–36 months) | Permanent workflow |

Transform is a **project**. Reliq is a **habit**. Banks that migrate still maintain COBOL for a decade.

---

## 4. Why not IBM ADDI? (closest competitor)

| ADDI typically stronger | Reliq stronger (if executed) |
|-------------------------|------------------------------|
| Breadth, IBM ecosystem trust | AI investigation + evidence-or-silence + dossier UX |
| Mature discovery | Faster ticket → impact → export habit |

**Buy both or replace?** Short term: **both or ADDI-only**. Replace ADDI only after 12–24 months of proven fewer incidents / faster tickets *and* completeness parity. Today Reliq **does not displace ADDI** — it sits beside as investigation habit, or loses to “we already paid IBM.”

**Wedge vs ADDI:** Not more discovery — **investigation in minutes with proof, in the engineer workflow**.

---

## 5. Who writes the check?

| Role | Buys? |
|------|-------|
| Developer | Champion only — **No** |
| Tech Lead | Influence |
| Architect | Technical veto |
| **Director (App Dev / Mainframe)** | **Often yes** |
| VP Engineering / Platforms | Multi-LOB yes |
| CTO | Sponsors large deals |
| CISO | Must approve deploy |

GTM: pilot with Director + ROI hours; CISO path for on-prem. Do not sell primarily to developers on social.

---

## 6. Buying triggers (when HSBC starts looking)

| Trigger | Why they search |
|---------|-----------------|
| Production incident from unknown dependency | Never again without blast radius |
| SME retirement / leave | Key-person risk |
| Audit / regulatory finding | Evidence trail |
| Change board rejects / rework | Incomplete impact |
| Backlog aging (tickets stuck in analysis) | Throughput |
| Modernization stall | Scope safely while Transform runs |
| M&A / second legacy estate | Unknown blast radius |
| IBM renewal / ADDI dissatisfaction | Cost + unused portal |

**Hottest for Reliq’s wedge:** incident, SME loss, audit, change-board pain.  
**Weakest:** “We want AI” → buys watsonx/Copilot.

---

## 7. Fortune 500 install (purchasing friction)

| Step | Pain |
|------|------|
| Security questionnaire | 2–8 weeks; AI + source access |
| On-prem Docker/Helm | Starter-grade; secrets easy to miss |
| Auth | JWT exists; **OIDC stub** — Tier-1 blocker |
| Source of truth | Endevor/PDS vs incomplete Git mirror = confidently wrong graph |
| Estate build | Hours–days; value gated on completeness |
| First aha | 30–90 min **after** healthy estate |

**Onboarding score:** ~3/10 Tier-1 bank; ~6/10 mid-market with Git-source estates.

**Time to value**

| Horizon | Verdict |
|---------|---------|
| Day 1 | Setup — weak unless sample estate |
| **Week 1** | **Must hit aha** or churn |
| Month 1 | Habit + expand seats |
| Month 2+ | Only for SSO/scale hardening — not first value |

---

## 8. CTO paid-pilot decision (as of July 2026)

**Paid enterprise pilot:** **No.**  
**Gated proof-of-value / design partnership:** **Yes**, after gates.

### Biggest blocker

Cannot answer for Risk/CISO:  
> If Reliq says blast radius is X, what was *not* scanned, and will it invent a dependency?

### Must be true before paid pilot

1. Air-gap / no-egress or approved private LLM (CISO)  
2. Real SSO **or** documented air-gapped JWT (not OIDC theater)  
3. Productized completeness disclaimer (attested vs unknown)  
4. One LOB, Git-accessible COBOL/JCL estate + Director sponsor  
5. Pre-agreed success metrics + kill criteria  
6. Fixed-fee POV; data on-prem  

### Suggested POV success metrics

| Metric | Target (90 days) |
|--------|------------------|
| Median investigation time | ≥50% reduction |
| Time to blast-radius artifact | &lt;30 min after estate ready |
| SME hours per CR | ≥30% fewer |
| Engineer confidence (1–5) | +1 point |
| Evidence pack on change record | ≥80% of pilot CRs |
| False-confidence misses | **0** serious |
| Install → first useful impact | ≤5 business days |

### Expand team → org when

Hit SOW metrics; zero trust failures; CISO scale sign-off; **pull** from other teams; clear TCO vs ADDI; onboarding playbook in days.

---

## 9. Moat (organization memory)

```
Source → Static analysis → Estate knowledge graph
  → Investigation history → Engineer feedback → Evidence
  → Change history → SME knowledge → Organization memory
```

Harder to replace than a parser or an IDE. Per-tenant graph depth + dossiers + annotations = switching cost.

---

## 10. Can Reliq become a $10B company?

### Why it could

- Durable BAU mainframe market (maintenance >> migration spend)  
- Expand: languages → federation → change-board system of record  
- Moat: org memory per tenant  
- Platform: investigation → impact → test scope → audit export  

### Why it might not

- IBM ADDI + watsonx bundle  
- One missed caller → radioactive  
- Endevor never yields clean estate  
- GTM / IBM politics  
- Scope creep (codegen, AIOps, Endevor replacement)  

**$10B path:** Own **legacy change intelligence** category — not “AI IDE that replaces IBM.”

### Pricing sketch

| Segment | Model |
|---------|-------|
| Pilot | Fixed 90-day POV |
| Production | Seat + estate/MLOC |
| Air-gap | Premium multiple |
| Avoid | Pure LLM consumption markup as core value |

---

## 11. Michael Seibel — fund or not?

**Conditional Yes / Strong Maybe** — not slam-dunk, not hard No.

| Criterion | Judgment |
|-----------|----------|
| Problem | Yes — painful, recurring |
| Market | Yes — large, durable |
| Timing | Yes — SME retirement + AI + modernization budgets |
| Differentiation | Clear if vs ADDI/watsonx *budgets*; weak as COBOL Copilot |
| Execution | Credible wedge; enterprise gaps visible |
| Distribution | Hardest part |
| Moat | Emerging, not locked |
| Billion potential | Yes as change intelligence; No as IDE |

**Brutal one-liner:**  
Fund the company that makes every mainframe change start with proof — not another AI that writes COBOL. Show one bank team that cut investigation from days to hours on real tickets, and that IBM couldn’t kill with a bundle discount.

YC will ask: **Who is using it? Who begged you to build it? Who can’t go back?**  
Biggest gap is **evidence of demand**, not another feature.

---

## Next focus (advisor priorities)

1. **One enterprise pilot** with measured outcomes  
2. **Metrics:** investigation time, blast-radius time, SME load, confidence, incidents/rework  
3. **TTFV:** install → first useful investigation  
4. **Trust:** evidence, coverage honesty, explicit “I don’t know”  

---

## Related

- [Feature audit](01-feature-audit.md)
- [Outcome audit](02-outcome-audit.md)
- [Audits index](README.md)
- [Website & pitch](../marketing/RELIQ_WEBSITE_AND_PITCH.md)
