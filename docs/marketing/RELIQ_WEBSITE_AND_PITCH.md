# RELIQ — Website & Pitch Brief

> **Hand this to:** designers, web developers, agencies, sales, and investors.
>
> **Product:** RELIQ — AI-native Application Understanding Platform and IDE for IBM mainframe estates.
>
> **Tagline:** Engineering the Future of Legacy Systems.
>
> **Status:** Grounded in shipping capabilities as of July 2026. Roadmap items are labeled honestly.

---

## Table of Contents

0. [Quick Reference — Start Here](#quick-reference--start-here)
1. [Part A — Brand Foundation](#part-a--brand-foundation)
2. [Part B — Website Page Copy](#part-b--website-page-copy)
3. [Part C — Pitch Kit](#part-c--pitch-kit)
4. [Part D — Build Notes for the Website Team](#part-d--build-notes-for-the-website-team)

---

# Quick Reference — Start Here

## One-Liner

**RELIQ is the change intelligence platform for legacy enterprise systems** — it reconstructs how mission-critical software connects, proves what a change will affect, and gives engineers evidence-backed confidence before they touch production.

*(Alternate short form: RELIQ helps mainframe teams understand COBOL and JCL estates before they change them — with local indexing, dependency graphs, and AI answers backed by clickable citations.)*

## Diligence

Full feature / outcome / PMF audits: [docs/audits/](../audits/README.md).

## Executive Summary

Mainframes still run payroll, payments, insurance, and government benefits. The code works. The people who understand it are retiring. The tools they use were built for editing, not for answering *"what breaks if we change this?"*

**RELIQ is the Investigation Workspace and change intelligence layer for that gap.**

Point it at a source folder. RELIQ parses COBOL and JCL locally, builds a property graph of programs, copybooks, jobs, datasets, and tables, and lets teams investigate the estate in plain language — with answers linked to real files and graph relationships, not AI guesses.

| Audience | What they get |
|----------|---------------|
| **CIO / VP Engineering** | De-risk modernization, accelerate onboarding, keep analysis on-prem |
| **Modernization leads** | End-to-end dependency maps and exportable evidence for migration planning |
| **COBOL / JCL developers** | Fast local search, interactive graphs, chat that cites source |
| **Systems integrators** | Repeatable discovery playbooks that shrink weeks of inventory to days |
| **Investors** | Category-defining platform at the intersection of legacy modernization and trustworthy AI |

**Business model:** Desktop → Team → Enterprise licensing, plus on-prem server for production deployments and SI channel for modernization engagements.

**Ask:** [Insert round / amount]. Use of funds: engineering (parsers, enterprise, live LPAR), GTM (SI partners, flagship accounts), security/compliance.

---

## 30-Second Elevator Pitch

> Mainframes run the world's most critical transactions, but the engineers who understand them are retiring — and today's tools can't answer "what breaks if we change this?"
>
> RELIQ indexes COBOL and JCL locally, maps the estate as a dependency graph, and lets teams investigate in plain language — with citations to real files, not AI guesses.
>
> We're raising [amount] to scale enterprise deployment. I'd love to show you a live demo.

## 60-Second Elevator Pitch

> Banks, insurers, and governments still run core transactions on IBM mainframes. The code is stable. The experts are not.
>
> Developers spend most of their time *understanding* existing systems — not writing new code. Impact analysis is manual. Generic AI searches text; it doesn't understand JCL job flows, copybook chains, or DB2 references across files.
>
> RELIQ is an AI-native Investigation Workspace for mainframe estates. It indexes COBOL and JCL locally, builds a dependency property graph, and answers questions with citations you can click — not answers you have to trust.
>
> Unlike Copilot or Cursor, RELIQ uses Graph RAG: lexical search, semantic vectors, and graph traversal combined. Unlike IBM IDz, it's local-first, lightweight, and built for understanding — not just editing.
>
> We're raising [amount] to scale enterprise deployment and SI partnerships. I would love to show you a live demo on a real COBOL estate.

---

## Key Differentiators

| | TN3270 / ISPF | IBM IDz | Generic AI (Copilot, etc.) | **RELIQ** |
|---|---------------|---------|----------------------------|-----------|
| **Primary job** | Edit on host | Host-connected IDE | Code completion | **Estate understanding** |
| **Footprint** | Lightweight CLI | Heavy Eclipse, high RAM | Cloud-dependent | **~30MB Tauri shell, Rust core** |
| **Connection** | Always online to LPAR | Host-side agents | Sends code to cloud | **Local-first; no LPAR required for analysis** |
| **Dependency insight** | Manual SRCHFOR | Workspace search | No graph model | **Deterministic property graph** |
| **AI** | None | Basic completion | Text similarity only | **Graph RAG: lexical + vector + graph** |
| **Trust model** | None | Manual verification | Hallucination risk | **Clickable citations to file/line** |
| **Deployment** | Per-seat emulator | Complex workstation setup | SaaS data residency issues | **Portable binary; optional on-prem server** |

## Narrative Arc (use everywhere)

```
PROBLEM  →  Teams can't see how JCL, COBOL, copybooks, and DB2 connect.
           Experts retire. Change fear blocks modernization.

SOLUTION →  RELIQ indexes locally, maps dependencies, investigates with evidence.

PROOF    →  Rust monorepo, 17 workspaces, Graph RAG, deterministic graphs,
           thin-client + on-prem server path.

ASK      →  Book a demo · Pilot on your estate · [Investor: raising X for Y]
```

---

# Part A — Brand Foundation

## Brand Story

Mainframes still run the world's most critical transactions. The code works. The people who understand it are retiring. The tools that remain were designed for a different era.

**Developers spend far more time understanding existing systems than writing new code.** RELIQ makes enterprise mainframe estates legible: indexed locally, mapped as a property graph, and queryable in natural language — with **citations you can click**, not guesses you have to trust.

RELIQ is not another AI coding assistant. It is the **reasoning layer for legacy systems**.

## Category Definition

| What RELIQ is | What RELIQ is not |
|---------------|-------------------|
| Application Understanding Platform | Generic Copilot / autocomplete |
| Investigation Workspace for COBOL/JCL estates | Syntax highlighter with chat bolted on |
| Evidence-backed Graph RAG on dependency graphs | Text-only semantic search |
| Local-first desktop IDE (Tauri + Rust) | Heavy Eclipse plugin requiring host agents |
| Change-risk intelligence before you edit | Code generation without context |

## Core Promise

**Understand before you change.**

Every architectural decision optimizes for comprehension, traceability, and confidence — not vanity code generation.

## Before / After

| Before RELIQ | After RELIQ |
|--------------|-------------|
| Weeks of manual inventory and spreadsheet impact analysis | Indexed estate graph in hours from a source folder |
| "Ask Bob — he's the only one who knows this job flow" | Natural language investigation with citations to source |
| SRCHFOR and grep across thousands of members | Hybrid search: lexical + semantic + graph traversal |
| AI answers you can't verify in a regulated environment | Clickable evidence cards linked to files and graph entities |
| Six tools: emulator, IDE, docs, spreadsheets, chat, diagrams | One shell: editor, terminal, jobs, datasets, graphs, investigation |
| Security blocks cloud AI on proprietary code | Local-first analysis; optional on-prem server for keys and engines |

## Voice & Tone

- **Authoritative, not arrogant.** Speak like the best senior mainframe engineer on the team.
- **Evidence-first.** "Here is the program, the file, the line" — never "I think."
- **Premium and precise.** Short sentences. No buzzword soup. No purple-gradient AI clichés.
- **Honest about maturity.** Ship what exists; label roadmap clearly. Investors and buyers respect truth.

## Visual Direction

### Product aesthetic (IDE)

- **Graphite theme** — dark/light parity, indigo + cyan accents
- **Dense, professional UI** — built for 8-hour engineering sessions
- **React Flow graphs** — dependency and job-flow visualizations as hero imagery
- **Monaco editor** — VS Code-grade editing for COBOL, JCL, PL/I

### Marketing site (splash / hero)

- **Dark + gold branded splash** — intentional contrast to the graphite IDE
- Hero should feel like opening a vault, not landing on a SaaS template
- Full-bleed product screenshots; no floating card collages on stock gradients

### Guardrails

- Avoid Inter, Roboto, Arial as display fonts
- Brand name **RELIQ** dominates the first viewport — not buried in nav
- No purple-on-white AI-startup palettes; no warm cream + terracotta editorial tropes
- Anchor on graphite, gold accent (splash), indigo/cyan (product UI)

## Audience Personas

| Persona | Pain | What they want | Message |
|---------|------|----------------|---------|
| **CIO / VP Engineering** | Retiring workforce, modernization risk, audit exposure | De-risk change, defensible on-prem AI | Turn tribal knowledge into a queryable estate graph — locally, with citations |
| **Modernization Lead** | Invisible JCL → COBOL → copybook → DB2 chains | End-to-end maps, exportable evidence | See what touches what before you propose the migration slice |
| **COBOL / JCL Developer** | Slow search, no architectural context | Fast index, graphs, cited chat | Ask the estate a question. Get a path to the source |
| **Systems Integrator** | Discovery phases eat margin | Repeatable tooling, on-prem deploy | Shrink discovery from weeks to days |
| **Investor** | Legacy market "unsexy"; generic AI misses structure | Category, moat, enterprise path | The reasoning layer for the mainframe economy — local-first, graph-native, citation-backed |

---

# Part B — Website Page Copy

> Each page: **Purpose → URL → Headline → Body → CTA**
> Copy is ready to paste into Framer, Webflow, Next.js, or a static site generator.

---

## Page 1: Home (`/`)

**Purpose:** Convert visitors in 30 seconds. Establish category, pain, solution, proof. Drive demo bookings.

### Hero

**Brand:** RELIQ

**Headline:** Understand your mainframe estate before you change it.

**Subhead:** RELIQ indexes COBOL and JCL locally, maps dependencies as a property graph, and answers investigation questions with citations — not guesses.

| CTA | Label |
|-----|-------|
| Primary | Book a live demo |
| Secondary | Download early access |

**Hero visual:** Full-bleed dark screenshot — Investigation Workspace with cited AI answer and Dependency Explorer graph. Optional gold accent on splash framing.

**Trust line:** Local-first · Graph RAG · COBOL · JCL · Evidence-backed answers

---

### Section 1 — The Problem

**Eyebrow:** Why legacy teams are stuck

**Headline:** Your most critical systems are also your least understood.

Banks, insurers, and governments run core transactions on IBM mainframes. The code is stable. The experts are not. Green-screen tooling and decades-old Eclipse workflows cannot map how a JCL job, COBOL program, copybook, and DB2 table connect — let alone answer *"what breaks if we change this?"* in minutes.

- COBOL-skilled engineers retire faster than teams can hire
- Impact analysis stays manual, spreadsheet-driven, and error-prone
- Generic AI searches text; it does not understand mainframe structure
- Change fear slows modernization — even when the business case is clear

**CTA:** See how RELIQ works → `/how-it-works`

---

### Section 2 — The Solution

**Eyebrow:** Built for understanding

**Headline:** An Investigation Workspace for enterprise estates.

RELIQ is not a chat box on top of an editor. It is a local reasoning platform: parse the estate, store relationships in SQLite, retrieve across lexical, semantic, and graph modes, and return answers you can verify in one click.

| Pillar | One line |
|--------|----------|
| **Index locally** | COBOL/JCL static analysis, fingerprinted re-index, offline-capable cache |
| **Map as a graph** | Programs, copybooks, datasets, tables, jobs — connected with deterministic edges |
| **Investigate with evidence** | Graph RAG chat with citations to real files and graph entities |

**CTA:** Explore the product → `/product`

---

### Section 3 — Product Snapshot

**Headline:** Seventeen workspaces. One estate graph.

RELIQ ships a full developer shell — Monaco editing, terminal emulation, job and dataset explorers — with investigation and dependency visualization at the center.

| Capability | What it does |
|------------|--------------|
| Estate Index | Scan COBOL, JCL, copybooks; cache in SQLite; re-index only what changed |
| Dependency Explorer | Interactive React Flow graphs; Guide/Expert modes; progressive expand |
| AI Investigation | Natural language questions with structured answers and citation cards |
| Editor & Flows | Monaco for COBOL/JCL/PL/I; call-flow and job-flow views |
| Hybrid Search | Lexical + graph + vector retrieval across the whole estate |
| Operations Shell | Jobs, spool, terminal, datasets, compile wizard, connections |

**CTA:** Book a demo → `/contact`

---

### Section 4 — Proof

**Headline:** Architecture you can defend in a boardroom.

RELIQ is a Rust monorepo behind a Tauri v2 desktop shell — not an Electron wrapper with a Python sidecar. Analysis runs locally by default. For production, a licensed on-prem analysis server keeps proprietary engines and LLM keys off the client.

- 30+ modular Rust crates: parsers, graph, retrieval, agents, evidence engine
- Property graph in SQLite with WAL-optimized cache
- Hybrid Graph RAG: lexical + semantic vectors + graph traversal
- Thin-client option with JWT-licensed server (Docker/Helm ready)
- Premium graphite UI with dark/gold branded entry experience

**CTA:** Read the architecture brief → docs or PDF

---

### Section 5 — Final CTA

**Headline:** Stop guessing. Start investigating.

**Subhead:** See RELIQ on a real COBOL/JCL estate in a 30-minute demo.

**CTA:** Book a demo · Request early access · Contact sales → `/contact`

---

## Page 2: Product (`/product`)

**Purpose:** Deep-dive for evaluators and champions. Show five modules with concrete capabilities.

**Headline:** Everything you need to understand a mainframe estate — in one desktop.

**Subhead:** Static analysis, dependency graphs, and evidence-backed AI in a local-first IDE.

### Module 1 — Estate Indexing

**Know what you have.**

Point RELIQ at a project folder. The estate engine walks the tree, classifies artifacts, and builds a fingerprinted index. Only changed files re-parse. Results land in a local SQLite cache for instant graph queries.

- COBOL: data divisions, COPY dependencies, CALL graphs, EXEC SQL extraction
- JCL: steps, DD cards, PROC expansion, symbolic substitution
- Incremental re-index on file change
- Estate snapshot merges all entities into one queryable graph

### Module 2 — Dependency Explorer

**See how it connects.**

Interactive graphs render program CALL relationships, copybook usage, and job flows. Guide mode simplifies large estates; Expert mode exposes depth and layout controls.

- React Flow canvas with progressive subgraph loading
- Program brief panel with intelligence summary
- Export for architecture reviews and migration planning
- Entry-point discovery for "where does execution start?"

### Module 3 — AI Investigation

**Ask the estate. Get evidence.**

The Investigation Workspace is the product's center of gravity. Ask in plain language — *"Which programs calculate interest?"* *"What jobs touch this dataset?"* — and receive structured answers with citation cards linked to source files and graph entities.

- Hybrid Graph RAG: lexical + semantic + graph retrieval, merged and de-duplicated
- Citation guardrails: answers map to files, programs, and relationships
- Impact analysis and business-logic search APIs
- Agent pipeline with execution memory for repeatable investigations
- Works without an API key (deterministic graph fallback); full RAG with configured LLM

### Module 4 — Editor & Language Flows

**Edit with context, not isolation.**

Monaco powers COBOL, JCL, and PL/I editing. Flow views overlay call and job sequences on the indexed estate — the editor always knows what program you're inside.

### Module 5 — Operations Shell

**One shell for analysis and operations.**

Job Explorer, Spool Viewer, TN3270 terminal, dataset browser, compile wizard, and connection profiles live alongside analysis workspaces. Live mainframe integration is on the roadmap; local estate analysis works today without a host connection.

**CTA:** Book a demo → `/contact`

---

## Page 3: How It Works (`/how-it-works`)

**Purpose:** Build technical credibility. Show the four-stage pipeline. Remove "how does this actually work?" objections.

**Headline:** From source folder to cited answer in four stages.

**Subhead:** No host agent required for local estate analysis.

### Pipeline

```mermaid
flowchart LR
  subgraph ingest [1_Ingest]
    Folder[SourceFolder]
    Parsers[COBOL_JCL_Parsers]
  end
  subgraph graph [2_Graph]
    SQLite[(SQLite_cache)]
    Entities[Entities_and_Edges]
  end
  subgraph retrieve [3_Retrieve]
    Lexical[Lexical]
    Vector[Semantic]
    GraphQ[Graph]
  end
  subgraph answer [4_Answer]
    LLM[LLM_with_context]
    Citations[Clickable_citations]
  end
  Folder --> Parsers --> SQLite --> Entities
  Entities --> Lexical
  Entities --> Vector
  Entities --> GraphQ
  Lexical --> LLM
  Vector --> LLM
  GraphQ --> LLM
  LLM --> Citations
```

| Stage | What happens |
|-------|--------------|
| **1 — Ingest** | Register a project folder. COBOL and JCL engines extract programs, copybooks, calls, SQL, DD names, and job steps. Output merges into a unified estate snapshot. |
| **2 — Graph** | Entities (programs, copybooks, tables, datasets, jobs) and edges (CALLS, USES_COPYBOOK, READS_DSN, WRITES_DSN, DECLARES_TABLE) persist in SQLite. WAL mode and fingerprinted invalidation enable near-instant reload. |
| **3 — Retrieve** | A question triggers hybrid retrieval: **lexical** (exact matches), **semantic** (vector similarity), **graph** (relationship traversal). Hits merge, de-duplicate, and format into structured context. |
| **4 — Answer** | The orchestrator prompts the LLM with strict citation rules. The UI renders answer blocks, evidence cards, and clickable file paths. Uncertainty is shown — not hidden. |

**CTA:** See it on your estate — book a demo → `/contact`

---

## Page 4: Enterprise (`/enterprise`)

**Purpose:** Remove security and deployment blockers for CIOs and procurement.

**Headline:** Local-first analysis. Enterprise-grade deployment.

**Subhead:** Keep proprietary engines and LLM keys on infrastructure you control.

### Local-first by default

RELIQ parses and indexes on the developer's machine. No codebase upload to a vendor cloud. No constant LPAR connection required for analysis. Work offline on indexed estates.

### Deployment modes

| Mode | Description | Best for |
|------|-------------|----------|
| **Full-local** | Single desktop binary; all analysis in-process | Development, pilots, air-gapped |
| **Thin-client + server** | UI and terminal on desktop; licensed analysis server on-prem | Production, IP protection, centralized keys |
| **Remote server** | Same desktop binary targeting HTTP API | Staging, multi-seat lab |

The licensed **RELIQ Server** wraps the same API surface as the desktop engine — Axum HTTP, JWT license exchange, Docker and Helm deployment paths documented.

### Security (honest)

- LLM API keys stay on server in thin-client mode — never embedded in client builds
- Display cache on client for offline browse of previously synced snapshots
- TN3270 terminal remains local FFI for LPAR sessions
- Enterprise RBAC, audit logging, multi-user collaboration — **on roadmap (Phase 4)**

**CTA:** Talk to sales about enterprise deployment → `/contact`

---

## Page 5: Pricing (`/pricing`)

**Purpose:** Qualify leads. Frame tiers without inventing numbers.

**Headline:** Plans that match how legacy teams actually work.

**Subhead:** Start with a single estate. Scale to program-wide deployment.

> **Sales note:** Replace placeholders with actual pricing before launch. Do not invent ARR or customer counts.

| Tier | For | Includes | CTA |
|------|-----|----------|-----|
| **Desktop** | Individual developers, POC on one estate | Full-local desktop, indexing, graphs, Investigation Workspace, Monaco, email support | Request early access |
| **Team** | Modernization squads, SI delivery teams | Everything in Desktop + RELIQ Server (on-prem), JWT licenses, priority support, partner materials | Talk to sales |
| **Enterprise** | Banks, insurers, government, global IT | Everything in Team + Helm/Docker assistance, custom templates (roadmap), SSO/RBAC/audit (roadmap), dedicated success engineer | Contact enterprise sales |

### FAQ

**Do we send code to your cloud?**
No. RELIQ indexes locally. Thin-client mode runs analysis on your server.

**Which LLM providers?**
OpenAI by default; provider layer is abstracted. Bring your own key.

**Does it replace IBM Developer for z/OS?**
RELIQ complements or replaces IDE workflows depending on team needs — especially for estate understanding, impact analysis, and AI investigation. Full host-compiler parity is not claimed today.

**CTA:** Talk to sales → `/contact`

---

## Page 6: Developers (`/developers`)

**Purpose:** Win technical evaluators. Show stack depth and why deterministic graphs matter.

**Headline:** Built by engineers who respect the machine.

**Subhead:** Rust core. Tauri shell. React 19 UI. Graphs you can trust.

RELIQ is a Cargo monorepo with 30+ Rust crates — not a script wrapper around an LLM. Parsers, graph algorithms, retrieval, evidence engine, agents, and planner pipelines are first-class modules. The desktop app is Tauri v2 (~30MB footprint vs Electron bloat).

### Why developers choose RELIQ

| Alternative | RELIQ advantage |
|-------------|-----------------|
| Semantic-only search | **Deterministic graphs** on mainframe structure |
| Chat answers | **Citations** you can verify |
| Host-side search agents | **Local index** with instant reload |
| Six disconnected tools | **One shell** for editor, terminal, jobs, investigation |

### Stack

| Layer | Technology |
|-------|------------|
| Desktop | Tauri v2 |
| Frontend | React 19, TypeScript, Vite, TailwindCSS |
| State | Zustand, TanStack Query |
| Graphs | React Flow |
| Editor | Monaco |
| Backend | Rust 2024, SQLite, lib3270 FFI |

**CTA:** Request developer preview · Read docs

---

## Page 7: Partners (`/partners`)

**Purpose:** Recruit SIs. Frame margin and repeatable discovery.

**Headline:** Shrink discovery. Expand margin.

**Subhead:** A repeatable estate intelligence layer for systems integrators.

Every mainframe modernization engagement starts with *"what do we have?"* RELIQ turns weeks of manual inventory into indexed graphs and investigable knowledge — on the client's infrastructure.

- Repeatable discovery playbooks
- Thin-client + on-prem server fits client security reviews
- Demo-ready sample estates (e.g., AWS CardDemo)
- Investigation outputs exportable for architecture deliverables

**CTA:** Become a partner → `/contact`

---

## Page 8: About / Investors (`/about`)

**Purpose:** Investor narrative, market thesis, moat, honest roadmap, the ask.

**Headline:** The reasoning layer for the mainframe economy.

**Subhead:** A category-defining platform at the intersection of legacy modernization and trustworthy AI.

### Market

- Mainframes process **trillions of dollars** in transactions annually — banking, insurance, retail, government
- Workforce cliff: COBOL expertise retires; training pipelines are insufficient
- Incumbent tooling (IDz, emulators) was not built for AI-native understanding
- Generic AI lacks graph structure for JCL → COBOL → copybook → DB2 chains
- **RELIQ owns "understand before you change"** — evidence-backed, local-first, mainframe-specific

### Moat

1. **Graph-native RAG** — lexical + vector + property graph (not text chunks alone)
2. **Mainframe parsers in Rust** — COBOL, JCL, estate engine, incremental index
3. **Local SQLite cache** — WAL-optimized, fingerprinted, offline-capable
4. **Citation-first AI** — prompts enforce evidence; UI renders clickable sources
5. **Deployment flexibility** — full-local to thin-client + licensed server
6. **Agent pipeline** — planner, specialists, execution memory (compounding investigations)

### Traction hooks (customize — do not fabricate)

- [Insert pilot conversations, LOIs, or design partners]
- [Insert SI partnerships in discussion]
- [Insert flagship account progress]

### Roadmap (honest)

| Phase | Status | Highlights |
|-------|--------|------------|
| Phase 0 — Repository | **Done** | Monorepo, Tauri, React, CI, docs |
| Phase 1 — Core Platform | **Mostly done** | Monaco, terminal UI, splash/login, settings |
| Phase 2 — Analysis Engine | **Mostly done** | COBOL/JCL parsers, dependency graphs, entry points |
| Phase 3 — AI Capabilities | **Partial** | Graph RAG, investigation, agents; streaming in progress |
| Phase 4 — Enterprise | **Planned** | RBAC, audit, collaboration, updater |

### Business model

- Desktop / Team / Enterprise licensing
- SI partner channel for modernization engagements
- Server license for on-prem analysis and key custody

### The ask

- **Raising:** [Insert round / amount]
- **Use of funds:** Engineering (parsers, enterprise, live LPAR), GTM (SI partners, flagship accounts), security/compliance
- **Milestones:** Enterprise pilots, thin-client production, business-rule extraction at scale

**CTA:** Request investor deck → `/contact`

---

## Page 9: Contact (`/contact`)

**Purpose:** Capture qualified leads. Route by intent.

**Headline:** See RELIQ on a real estate.

**Form:** Name · Work email · Company · Role · Estate size (files/programs) · Message

**CTAs:** Book demo · Request early access · Partner inquiry · Investor deck

---

## Global Footer

**Brand:** RELIQ — Engineering the Future of Legacy Systems

**Links:** Product · How it works · Enterprise · Pricing · Developers · Partners · About · Docs · Contact

**Legal:** Privacy · Terms · Security

**Microcopy:** Proprietary software. All rights reserved.

---

# Part C — Pitch Kit

## 5-Minute Investor Narrative

| Section | Time | Talk track |
|---------|------|------------|
| **Problem** | 45s | Workforce cliff + tooling gap. Developers spend most time understanding, not writing. Impact analysis is manual. Generic AI doesn't model JCL flows, copybook chains, or DB2 references. |
| **Market** | 45s | Mainframes remain the transactional backbone. Modernization budgets are large but blocked by fear — nobody has a trustworthy estate map. Addressable market: every org running z/OS with COBOL/JCL and an active change program. |
| **Product** | 90s | Desktop Investigation Workspace: **Ingest** (Rust parsers, fingerprinted index) → **Graph** (SQLite property graph) → **Investigate** (Graph RAG with citations) → **Operate** (Monaco, terminal, jobs, datasets). Demo moment: ask impact question → click citation → land in source with graph centered. |
| **Moat** | 45s | Mainframe-specific graph schema and parsers. Local-first + licensed on-prem server. Evidence engine and agent pipeline compound value. Category: understanding platform, not Copilot clone. |
| **Traction** | 30s | Shipping desktop with 17 workspaces, Graph RAG, dependency explorer. Phase 3 AI partial; Phase 4 enterprise planned. [Insert real pilots — do not fabricate] |
| **Business model** | 30s | Desktop / Team / Enterprise licensing. SI channel. Server license for on-prem. |
| **Ask** | 15s | Raising [amount] for engineering scale, enterprise features, GTM. 30-minute demo available this week. |

---

## Objection Handlers

| Objection | Response |
|-----------|----------|
| **"We already have IBM IDz."** | IDz is a capable host-connected IDE. RELIQ is optimized for **estate understanding**: local indexing, dependency graphs, citation-backed investigation without host agents. Use RELIQ for discovery and impact analysis even if IDz remains for compile-debug. |
| **"We use Copilot / Cursor."** | Generic assistants search text similarity. They don't model **CALL graphs, JCL PROC expansion, or dataset dependencies**. "What jobs write this dataset?" is a graph question, not a grep question. |
| **"Mainframes are dying."** | MIPS consumption and modernization spend say otherwise. The risk isn't that mainframes disappear — it's that **knowledge disappears** while systems keep running. |
| **"We can't send code to AI cloud."** | You don't have to. RELIQ indexes locally. Thin-client mode keeps keys and engines on **your** server. |
| **"AI hallucinates."** | RELIQ is designed for evidence. Retrieval assembles structured context; prompts enforce citations; UI renders clickable sources. Uncertainty is displayed. Investigation software, not creative writing. |
| **"How is this different from docs?"** | Documentation goes stale. RELIQ rebuilds the graph from source on index, accepts developer feedback, and answers ad-hoc questions docs never anticipated. |

---

## Live Demo Script (30 minutes)

### Pre-demo

- Open RELIQ with indexed estate (e.g., AWS Mainframe Modernization CardDemo)
- Confirm estate build complete and RAG status visible
- Optional: OpenAI key configured for full semantic RAG

### Act 1 — The estate (5 min)

1. Show Welcome / project registration — "Point at a folder, not a mainframe connection"
2. Open file tree — COBOL, JCL, copybooks grouped by type
3. State file count and index fingerprint in status bar

**Talk track:** "RELIQ knows what's in the estate before we ask a single question."

### Act 2 — The graph (8 min)

1. Open Dependency Explorer — entry program or high-centrality node
2. Switch Guide vs Expert mode; demonstrate progressive expand (+N)
3. Click a program — show brief panel and dependencies
4. Optional: COBOL / JCL flow view in editor

**Talk track:** "This is deterministic — not an LLM drawing a diagram."

### Act 3 — Investigation (10 min)

1. Open Investigation Workspace
2. Ask: "Which programs have the most impact?" or "What business logic calculates interest?"
3. Show structured answer blocks and evidence cards
4. **Click a citation** — file opens; graph centers on program
5. Follow-up impact question

**Talk track:** "Every claim has a path back to source. That's what makes this deployable in regulated environments."

### Act 4 — Enterprise story (5 min)

1. Show Settings — connection profiles, AI configuration
2. Mention thin-client + RELIQ Server deployment
3. Walk roadmap: RBAC, audit, collaboration

**Talk track:** "Pilot locally today. Scale to on-prem server when security reviews require it."

### Close (2 min)

- Recap: Understand before you change
- CTA: Pilot on their estate · Introduce SI partner · Next meeting with security architect

---

## SEO & Open Graph (Homepage)

**Title:** RELIQ — AI-Native Mainframe Investigation Platform | Understand Before You Change

**Meta description:** RELIQ indexes COBOL and JCL estates locally, maps dependencies as a property graph, and answers investigation questions with Graph RAG and clickable citations. Book a demo.

**OG title:** RELIQ — Engineering the Future of Legacy Systems

**OG description:** The Investigation Workspace for IBM mainframe estates. Local-first. Graph-native. Evidence-backed AI.

**Keywords (natural use):** mainframe modernization, COBOL IDE, JCL analysis, dependency graph, Graph RAG, application understanding, z/OS developer tools, legacy system investigation

---

# Part D — Build Notes for the Website Team

## Site Map

```
/                 Home — hero, problem, solution, product, proof, CTA
/product          Five modules deep-dive
/how-it-works     4-stage pipeline + diagram
/enterprise       Deployment, security, on-prem server
/pricing          Tier narrative + FAQ
/developers       Stack, why pay, docs link
/partners         SI channel story
/about            Investor narrative + roadmap
/contact          Demo request form
```

**Single-page alternative:** Home contains all sections as anchored scroll; `/product` and `/enterprise` remain separate for SEO.

## Conversion-Optimized Section Order

1. Hero — brand + one promise + demo CTA
2. Problem — pain identification
3. Solution — Investigation Workspace positioning
4. Product visual — graph + chat screenshot
5. How it works — 4 stages (credibility)
6. Enterprise / security — removes CIO blocker
7. Pricing — qualifies leads
8. Developer / partner — secondary personas
9. Final CTA band

## Asset Checklist

| Asset | Description | Source |
|-------|-------------|--------|
| Hero screenshot | Investigation + graph side by side | Desktop app capture |
| Graph close-up | Dependency Explorer with expand affordance | CardDemo capture |
| Citation click | Chat answer with file path link | Investigation capture |
| Splash frame | Dark/gold branded entry | Splash screen |
| Architecture diagram | 4-stage pipeline | Mermaid from this doc |
| Stack diagram | Tauri / Rust / React | ProductOverview |
| Terminal shot | TN3270 in shell | Optional |

**Do not use:** Stock team-at-laptop photos, generic server rooms, purple AI brain illustrations.

## Motion & Interaction

- **Hero:** Slow parallax on screenshot; gold line accent animates once on load
- **Graph section:** Subtle node-pulse on dependency screenshot
- **How it works:** Step indicators advance on scroll
- **CTA buttons:** Magnetic hover optional; no excessive bounce
- **Avoid:** Floating particles, gradient meshes, typing-effect buzzwords

## Conversion Goals

| Goal | Mechanism |
|------|-----------|
| Book demo | Primary CTA every viewport; Calendly or form |
| Early access | Email waitlist capture |
| Investor deck | `/about` CTA; gated PDF |
| Partner inquiry | `/partners` form |
| Developer eval | Docs link + preview request |

## Design Anti-Patterns

- Do not bury RELIQ brand behind a generic headline in hero
- Do not use card grids in the first viewport
- Do not place stats, testimonials, and pricing above the fold
- Do not use purple-on-white "AI startup" palette
- Do not invent customer logos or revenue numbers

## Launch Checklist

- [ ] Replace pricing placeholders with real numbers
- [ ] Add real contact email and demo scheduling link
- [ ] Legal pages (Privacy, Terms) stubbed
- [ ] OG image exported (1200×630, dark/gold brand)
- [ ] Analytics on CTA clicks
- [ ] Mobile: hero stacks brand → headline → CTA → image

---

## Appendix — RELIQ Philosophy

### The 5 Rules

1. **Never optimize for code generation. Optimize for understanding.**
2. **The AI should think like the best senior developer on the team.**
3. **Answer WHY before HOW.**
4. **Every AI answer must include evidence. Never answer "I think."**
5. **Never hide uncertainty. Display confidence scores.**

### What Buyers Are Really Purchasing

| Buyer fear | RELIQ answer |
|------------|--------------|
| "We will break production" | Impact graphs and cited investigations before edits |
| "Our experts are leaving" | Estate knowledge encoded in index + graph + chat |
| "AI is not trustworthy" | Citations, graph retrieval, local execution |
| "Security will block cloud AI" | Local-first; on-prem server option |
| "Modernization stalls in discovery" | Index + investigate in days, not quarters |

---

*Document version: 2.0 — July 2026*
*Sources: README.md, ProductOverview.md, ApplicationUnderstandingPlatform.md, Roadmap.md, Deployment.md*
*Maintainer: Update pricing, traction, and ask sections before public launch.*
