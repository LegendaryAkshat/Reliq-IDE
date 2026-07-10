# RELIQ — Premium Website & Pitch Brief

> **Purpose:** Hand this document to a designer, web developer, or agency to build a premium marketing website — and use the same file as your investor and enterprise sales narrative.
>
> **Product:** RELIQ — AI-native Application Understanding Platform and IDE for IBM Mainframe ecosystems.
>
> **Tagline:** Engineering the Future of Legacy Systems.
>
> **Status:** Grounded in shipping capabilities as of July 2026. Roadmap items are labeled honestly.

---

## Table of Contents

1. [Part A — Brand & Website System](#part-a--brand--website-system)
2. [Part B — Full Website Page Copy](#part-b--full-website-page-copy)
3. [Part C — Pitch Kit](#part-c--pitch-kit)
4. [Part D — Build Notes for the Website Team](#part-d--build-notes-for-the-website-team)

---

# Part A — Brand & Website System

## Brand Story

Mainframes still run the world’s most critical transactions — payroll, payments, insurance claims, government benefits. The code works. The people who understand it are retiring. The tools that remain were designed for a different era.

RELIQ exists because **developers spend far more time understanding existing systems than writing new code.** We built an Investigation Workspace that makes enterprise mainframe estates legible: indexed locally, mapped as a property graph, and queryable in natural language with **citations you can click** — not guesses you have to trust.

RELIQ is not another AI coding assistant. It is the reasoning layer for legacy systems.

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

Every architectural decision in RELIQ optimizes for comprehension, traceability, and confidence — not vanity code generation.

## Voice & Tone

- **Authoritative, not arrogant.** Speak like the best senior mainframe engineer on the team.
- **Evidence-first.** “Here is the program, the file, the line” — never “I think.”
- **Premium and precise.** Short sentences. No buzzword soup. No purple-gradient AI clichés.
- **Honest about maturity.** Ship what exists; label roadmap clearly. Investors and buyers respect truth.

## Visual Direction

### Primary product aesthetic (IDE)

- **Graphite theme** — dark/light parity, indigo + cyan accents
- **Dense, professional UI** — built for engineers who work 8-hour sessions
- **React Flow graphs** — dependency and job-flow visualizations as hero product imagery
- **Monaco editor** — familiar VS Code-grade editing for COBOL, JCL, PL/I

### Marketing site exception (splash / hero)

- **Dark + gold branded splash** — intentional contrast to the graphite IDE
- Hero should feel like opening a vault, not landing on a SaaS template
- Full-bleed product screenshots; no floating card collages on stock gradients

### Typography guidance (for web team)

- Avoid Inter, Roboto, Arial as display fonts
- Pair a distinctive display face with a restrained body face
- Brand name **RELIQ** must be the dominant signal in the first viewport — not buried in nav

### Color guardrails

- Do **not** default to purple-on-white or purple-to-indigo AI-startup palettes
- Do **not** use warm cream + terracotta “editorial” tropes
- Anchor on graphite, gold accent (splash), indigo/cyan (product UI)

## Audience Personas

### 1. CIO / VP Engineering (Economic buyer)

- **Pain:** Retiring COBOL workforce, modernization program risk, audit exposure on undocumented changes
- **Wants:** De-risk change, accelerate onboarding, defensible AI that stays on-prem
- **Message:** “Turn tribal knowledge into a queryable estate graph — locally, with citations.”

### 2. Modernization Lead / Enterprise Architect (Champion)

- **Pain:** Impact analysis is manual; JCL → COBOL → copybook → DB2 chains are invisible in spreadsheets
- **Wants:** End-to-end dependency maps, natural language investigation, exportable evidence
- **Message:** “See what touches what before you propose the migration slice.”

### 3. COBOL / JCL Developer (User)

- **Pain:** ISPF search, green screens, slow Eclipse IDz, no architectural context in search results
- **Wants:** Fast local index, clickable graphs, chat that cites real files
- **Message:** “Ask the estate a question. Get an answer with a path to the source.”

### 4. Systems Integrator / Partner (Channel)

- **Pain:** Every client estate is a black box; discovery phases eat margin
- **Wants:** Repeatable analysis tooling, thin-client + on-prem server for client deployments
- **Message:** “Shrink discovery from weeks to days. White-label the reasoning layer.”

### 5. Investor (Capital)

- **Pain:** Legacy market is large but “unsexy”; incumbents are slow; generic AI misses mainframe structure
- **Wants:** Category creation, technical moat, enterprise deployment path, honest roadmap
- **Message:** “The reasoning layer for the $3T+ mainframe economy — local-first, graph-native, citation-backed.”

## Competitive Frame

| Capability | TN3270 / ISPF | IBM Developer for z/OS (IDz) | Generic AI (Copilot, etc.) | **RELIQ** |
|------------|---------------|------------------------------|----------------------------|-----------|
| Footprint | Lightweight CLI | Heavy Eclipse, high RAM | Cloud-dependent | **Ultra-light Tauri shell, Rust core** |
| Connection | Always online to LPAR | Host-side agents required | Sends code to cloud | **Local-first indexing & analysis** |
| Dependency insight | Manual SRCHFOR | Workspace search | No graph model | **Deterministic property graph** |
| AI | None | Basic completion | Text similarity only | **Graph RAG: lexical + vector + graph** |
| Evidence | None | Manual | Hallucination risk | **Clickable citations to file/line** |
| Deployment | Per-seat emulator | Complex workstation setup | SaaS data residency issues | **Portable binary; optional on-prem server** |

---

# Part B — Full Website Page Copy

> Each section below is structured as: **URL slug → Headline → Subhead → Body → Bullets → CTA**
> Copy is ready to paste into Framer, Webflow, Next.js, or a static site generator.

---

## Page 1: Home (`/`)

### Hero (first viewport — one composition only)

**Brand (display):** RELIQ

**Headline:** Understand your mainframe estate before you change it.

**Subhead:** RELIQ indexes COBOL and JCL locally, builds a dependency property graph, and answers investigation questions with citations — not guesses.

**Primary CTA:** Book a live demo

**Secondary CTA:** Download early access

**Hero visual:** Full-bleed dark screenshot — Investigation Workspace with a cited AI answer and Dependency Explorer graph visible. Gold accent on splash framing optional.

**Trust line (small, below CTAs):** Local-first · Graph RAG · COBOL · JCL · Evidence-backed answers

---

### Section: The problem (home scroll #1)

**Eyebrow:** Why legacy teams are stuck

**Headline:** Your most critical systems are also your least understood.

**Body:**
Banks, insurers, and governments still run core transactions on IBM mainframes. The code is stable. The experts are not. Green-screen tooling and decades-old Eclipse workflows cannot map how a JCL job, a COBOL program, a copybook, and a DB2 table connect — let alone answer “what breaks if we change this?” in minutes.

**Bullets:**
- COBOL-skilled engineers retire faster than teams can hire
- Impact analysis stays manual, spreadsheet-driven, and error-prone
- Generic AI assistants search text; they do not understand mainframe structure
- Change fear slows modernization — even when the business case is clear

**CTA:** See how RELIQ works →

---

### Section: The solution (home scroll #2)

**Eyebrow:** Built for understanding

**Headline:** An Investigation Workspace for enterprise estates.

**Body:**
RELIQ is not a chat box on top of an editor. It is a local reasoning platform: parse the estate, store relationships in SQLite, retrieve across lexical, semantic, and graph modes, and return answers you can verify in one click.

**Three pillars (icon + title + one line each):**

1. **Index locally** — COBOL/JCL static analysis, fingerprinted re-index, offline-capable cache
2. **Map as a graph** — Programs, copybooks, datasets, tables, jobs — connected with deterministic edges
3. **Investigate with evidence** — Graph RAG chat with citations to real files and graph entities

**CTA:** Explore the product →

---

### Section: Product snapshot (home scroll #3)

**Headline:** Seventeen workspaces. One estate graph.

**Body:**
RELIQ ships a full developer shell — Monaco editing, terminal emulation, job and dataset explorers — with investigation and dependency visualization at the center.

**Feature grid (6 tiles):**

| Tile | Title | One-liner |
|------|-------|-----------|
| 1 | Estate Index | Scan COBOL, JCL, copybooks; cache in SQLite; re-index only what changed |
| 2 | Dependency Explorer | Interactive React Flow graphs; Guide/Expert modes; progressive expand |
| 3 | AI Investigation | Natural language questions with structured answers and citation cards |
| 4 | Editor & Flows | Monaco for COBOL/JCL/PL/I; COBOL call-flow and JCL job-flow views |
| 5 | Hybrid Search | Lexical + graph + vector retrieval across the whole estate |
| 6 | Operations Shell | Jobs, spool, terminal, datasets, compile wizard, connections |

**CTA:** Book a demo →

---

### Section: Social proof frame (home scroll #4)

**Headline:** Architecture you can defend in a boardroom.

**Body:**
RELIQ is engineered as a Rust monorepo behind a Tauri v2 desktop shell — not an Electron wrapper with a Python sidecar. Analysis runs locally by default. For production, a licensed on-prem analysis server keeps proprietary engines and LLM keys off the client.

**Proof points (no fake logos — use capability statements):**
- 30+ modular Rust crates: parsers, graph, retrieval, agents, evidence engine
- Property graph stored in SQLite with WAL-optimized cache
- Hybrid Graph RAG: lexical (exact match) + semantic vectors + graph traversal
- Thin-client deployment option with JWT-licensed server (Docker/Helm ready)
- Premium graphite UI with intentional dark/gold branded entry experience

**CTA:** Read the architecture brief → (link to docs or PDF)

---

### Section: Final CTA (home footer band)

**Headline:** Stop guessing. Start investigating.

**Subhead:** See RELIQ on a real COBOL/JCL estate in a 30-minute demo.

**CTA:** Book a demo · Request early access · Contact sales

---

## Page 2: Product (`/product`)

**Headline:** Everything you need to understand a mainframe estate — in one desktop.

**Subhead:** RELIQ combines static analysis, dependency graphs, and evidence-backed AI in a local-first IDE.

### Module 1 — Estate Indexing

**Title:** Know what you have.

**Body:**
Point RELIQ at a project folder. The estate engine walks the tree, classifies COBOL, JCL, copybooks, and related artifacts, and builds a fingerprinted index. Only changed files re-parse. Results land in a local SQLite cache designed for instant graph queries.

**Bullets:**
- COBOL: data divisions, COPY dependencies, CALL graphs, EXEC SQL extraction
- JCL: steps, DD cards, PROC expansion, symbolic substitution
- Incremental re-index on file change
- Estate snapshot merges all entities into one queryable graph

### Module 2 — Dependency Explorer

**Title:** See how it connects.

**Body:**
Interactive dependency graphs render program CALL relationships, copybook usage, and job flows. Guide mode simplifies large estates; Expert mode exposes depth and layout controls. Click to expand; collapse when you need focus.

**Bullets:**
- React Flow canvas with progressive subgraph loading
- Program brief panel with intelligence summary
- Export for architecture reviews and migration planning
- Entry-point discovery for “where does execution start?”

### Module 3 — AI Investigation

**Title:** Ask the estate. Get evidence.

**Body:**
The Investigation Workspace is the product’s center of gravity. Ask questions in plain language — “Which programs calculate interest?” “What jobs touch this dataset?” — and receive structured answers with citation cards linked to source files and graph entities.

**Bullets:**
- Hybrid Graph RAG: lexical + semantic + graph retrieval merged and de-duplicated
- Citation guardrails: answers map to files, programs, and relationships
- Impact analysis and business-logic search APIs
- Agent pipeline with execution memory for repeatable investigations
- Works without an API key (deterministic graph fallback); full RAG with configured LLM

### Module 4 — Editor & Language Flows

**Title:** Edit with context, not isolation.

**Body:**
Monaco powers COBOL, JCL, and PL/I editing with syntax highlighting. Flow views overlay call and job sequences on top of the indexed estate — so the editor always knows what program you are inside.

### Module 5 — Operations Shell

**Title:** One shell for analysis and operations.

**Body:**
Job Explorer, Spool Viewer, TN3270 terminal, dataset browser, compile wizard, and connection profiles live alongside analysis workspaces. Live mainframe integration is on the roadmap; local estate analysis works today without a host connection.

**CTA:** Book a demo

---

## Page 3: How It Works (`/how-it-works`)

**Headline:** From source folder to cited answer in four stages.

**Subhead:** No host agent required for local estate analysis.

### Stage diagram (for design team — Mermaid)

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

### Stage 1 — Ingest

Register a project folder. COBOL and JCL engines extract programs, copybooks, calls, SQL, DD names, and job steps. The estate engine merges parsed output into a unified snapshot.

### Stage 2 — Graph

Entities (programs, copybooks, tables, datasets, jobs) and edges (CALLS, USES_COPYBOOK, READS_DSN, WRITES_DSN, DECLARES_TABLE) persist in SQLite. The cache uses WAL mode, memory-mapped pages, and fingerprinted invalidation for near-instant reload.

### Stage 3 — Retrieve

A user question triggers hybrid retrieval:
- **Lexical** — exact identifier and dataset matches
- **Semantic** — vector similarity over code chunks and metadata
- **Graph** — traverse relationships from any seed entity

Hits merge, de-duplicate, and format into a structured context block.

### Stage 4 — Answer

The orchestrator prompts the LLM with strict citation rules. The UI renders structured answer blocks, evidence cards, and clickable file paths. Uncertainty is shown — not hidden.

**CTA:** See it on your estate — book a demo

---

## Page 4: For Enterprise (`/enterprise`)

**Headline:** Local-first analysis. Enterprise-grade deployment.

**Subhead:** Keep proprietary engines and LLM keys on infrastructure you control.

### Local-first by default

RELIQ parses and indexes on the developer’s machine. No codebase upload to a vendor cloud. No constant LPAR connection required for analysis. Work offline on indexed estates.

### Deployment modes

| Mode | Description | Best for |
|------|-------------|----------|
| **Full-local** | Single desktop binary; all analysis in-process | Development, pilots, air-gapped |
| **Thin-client + server** | UI and terminal on desktop; licensed analysis server on-prem | Production, IP protection, centralized keys |
| **Remote server (settings)** | Same desktop binary targeting HTTP API | Staging, multi-seat lab |

The licensed **RELIQ Server** wraps the same API surface as the desktop engine — Axum HTTP, JWT license exchange, Docker and Helm deployment paths documented.

### Security narrative (honest)

- LLM API keys stay on server in thin-client mode — never embedded in client builds
- Display cache on client for offline browse of previously synced snapshots
- TN3270 terminal remains local FFI for LPAR sessions
- Enterprise RBAC, audit logging, and multi-user collaboration — **on roadmap (Phase 4)**

**CTA:** Talk to sales about enterprise deployment

---

## Page 5: Pricing (`/pricing`)

**Headline:** Plans that match how legacy teams actually work.

**Subhead:** Start with a single estate. Scale to program-wide deployment.

> **Note for sales:** Pricing below is a **website narrative framework**. Replace dollar amounts with your actual pricing before launch. Do not invent ARR or customer counts on the site.

### Tier 1 — Desktop

**For:** Individual developers and proof-of-concept on one estate

**Includes:**
- Full-local RELIQ desktop
- Estate indexing and dependency graphs
- Investigation Workspace (Graph RAG with your LLM key)
- Monaco editor and flow views
- Community / email support

**CTA:** Request early access

### Tier 2 — Team

**For:** Modernization squads and SI delivery teams

**Includes:**
- Everything in Desktop
- RELIQ Server (on-prem) for centralized analysis
- JWT license management
- Priority support
- Partner enablement materials

**CTA:** Talk to sales

### Tier 3 — Enterprise

**For:** Banks, insurers, government agencies, global IT

**Includes:**
- Everything in Team
- Helm/Docker deployment assistance
- Custom investigation templates (roadmap)
- SSO / RBAC / audit (roadmap)
- Dedicated success engineer

**CTA:** Contact enterprise sales

### FAQ snippets (pricing page)

**Q: Do we have to send our code to your cloud?**
A: No. RELIQ indexes locally. Thin-client mode runs analysis on your server.

**Q: Which LLM providers are supported?**
A: OpenAI by default; provider layer is abstracted. Bring your own key.

**Q: Does it replace IBM Developer for z/OS?**
A: RELIQ complements or replaces IDE workflows depending on team needs — especially for estate understanding, impact analysis, and AI investigation. It does not claim full host-compiler parity today.

---

## Page 6: For Developers (`/developers`)

**Headline:** Built by engineers who respect the machine.

**Subhead:** Rust core. Tauri shell. React 19 UI. Graphs you can trust.

**Body:**
RELIQ is a Cargo monorepo with 30+ Rust crates — not a script wrapper around an LLM. Parsers, graph algorithms, retrieval, evidence engine, agents, and planner pipelines are first-class modules. The desktop app is Tauri v2 (~30MB footprint vs Electron bloat).

### Why developers pay for RELIQ

- **Deterministic graphs** beat semantic-only search on mainframe code
- **Citations** beat chat answers you cannot verify
- **Local index** beats waiting on host-side search agents
- **One shell** for editor, terminal, jobs, and investigation — not six tools

### Stack (for technical evaluators)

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

## Page 7: For Partners (`/partners`)

**Headline:** Shrink discovery. Expand margin.

**Subhead:** RELIQ gives systems integrators a repeatable estate intelligence layer.

**Body:**
Every mainframe modernization engagement starts with “what do we have?” RELIQ turns weeks of manual inventory into indexed graphs and investigable knowledge — on the client’s infrastructure.

**Partner value:**
- Repeatable discovery playbooks
- Thin-client + on-prem server fits client security reviews
- Demo-ready sample estates (e.g., AWS CardDemo)
- Investigation outputs exportable for architecture deliverables

**CTA:** Become a partner

---

## Page 8: Investors / About (`/about`)

**Headline:** The reasoning layer for the mainframe economy.

**Subhead:** A category-defining platform at the intersection of legacy modernization and trustworthy AI.

### Market thesis

- Mainframes process **trillions of dollars** in transactions annually — banking, insurance, retail, government
- Workforce cliff: COBOL expertise is retiring; training pipelines are insufficient
- Incumbent tooling (IDz, emulators) was not built for AI-native understanding
- Generic AI coding tools lack graph structure for JCL → COBOL → copybook → DB2 chains
- **RELIQ owns the “understand before you change” category** — evidence-backed, local-first, mainframe-specific

### Product moat

1. **Graph-native RAG** — retrieval across lexical, vector, and property graph (not text chunks alone)
2. **Mainframe parsers in Rust** — COBOL, JCL, estate engine, incremental index
3. **Local SQLite cache** — WAL-optimized, fingerprinted, offline-capable
4. **Citation-first AI** — prompts enforce evidence; UI renders clickable sources
5. **Deployment flexibility** — full-local to thin-client + licensed server
6. **Agent pipeline** — planner, specialists, execution memory (compounding investigations)

### Roadmap honesty (builds investor trust)

| Phase | Status | Highlights |
|-------|--------|------------|
| Phase 0 — Repository | **Done** | Monorepo, Tauri, React, CI, docs |
| Phase 1 — Core Platform | **Mostly done** | Monaco, terminal UI, splash/login, settings |
| Phase 2 — Analysis Engine | **Mostly done** | COBOL/JCL parsers, dependency graphs, entry points |
| Phase 3 — AI Capabilities | **Partial** | Graph RAG, investigation, agents; streaming/completion in progress |
| Phase 4 — Enterprise | **Planned** | RBAC, audit, collaboration, updater |

### The ask (customize per meeting)

- **Raising:** [Insert round / amount]
- **Use of funds:** Engineering (parsers, enterprise, live LPAR), go-to-market (SI partners, flagship accounts), security/compliance
- **Milestones:** Enterprise pilots, thin-client production, business-rule extraction at scale

**CTA:** Request investor deck

---

## Page 9: Contact (`/contact`)

**Headline:** See RELIQ on a real estate.

**Form fields:** Name · Work email · Company · Role · Estate size (files/programs) · Message

**CTAs:** Book demo · Request early access · Partner inquiry · Investor deck

---

## Global Footer Copy

**Brand:** RELIQ — Engineering the Future of Legacy Systems

**Links:** Product · How it works · Enterprise · Pricing · Developers · Partners · About · Docs · Contact

**Legal:** Privacy · Terms · Security

**Microcopy:** Proprietary software. All rights reserved.

---

# Part C — Pitch Kit

## 60-Second Elevator Pitch

> Mainframes still run the world’s most important transactions, but the engineers who understand them are retiring — and the tools they use cannot answer “what breaks if we change this?”
>
> RELIQ is an AI-native Investigation Workspace for IBM mainframe estates. It indexes COBOL and JCL locally, builds a dependency property graph, and lets teams ask questions in plain language — with citations to real files and programs, not AI guesses.
>
> Unlike generic coding assistants, RELIQ uses Graph RAG: lexical search, semantic vectors, and graph traversal combined. Unlike IBM IDz, it is local-first, ultra-lightweight, and built for understanding — not just editing.
>
> We are raising [amount] to scale enterprise deployment and SI partnerships. I would love to show you a live demo on a COBOL estate.

---

## 5-Minute Investor Narrative

### 1. Problem (45 sec)

Enterprise mainframe teams face a workforce cliff and a tooling gap. Developers spend most of their time understanding code, not writing it. Impact analysis is manual. Generic AI does not understand JCL job flows, copybook chains, or DB2 references across files.

### 2. Market (45 sec)

Mainframes remain the transactional backbone of banking, insurance, government, and retail. Modernization budgets are large but blocked by fear — because nobody has a trustworthy map of the estate. The addressable market is every organization running z/OS with COBOL/JCL and an active change program.

### 3. Product (90 sec)

RELIQ is a desktop Investigation Workspace:
- **Ingest:** Rust parsers for COBOL and JCL; fingerprinted local index
- **Graph:** Property graph in SQLite — programs, copybooks, datasets, tables, jobs
- **Investigate:** Hybrid Graph RAG with citation-backed answers
- **Operate:** Full IDE shell — Monaco, terminal, jobs, datasets

Demo moment: Ask “which programs have the most impact?” → click a citation → land in source with dependency graph centered.

### 4. Moat (45 sec)

- Mainframe-specific graph schema and parsers (not a thin LLM wrapper)
- Local-first architecture with optional licensed on-prem server
- Evidence engine and agent pipeline compound investigation value
- Category positioning: understanding platform, not Copilot clone

### 5. Traction & honesty (30 sec)

- Shipping desktop with 17 workspaces, Graph RAG, dependency explorer
- Phase 3 AI partial; Phase 4 enterprise planned
- [Insert your real pilot conversations, LOIs, or design partners here — do not fabricate]

### 6. Business model (30 sec)

- Desktop / Team / Enterprise licensing
- SI partner channel for modernization engagements
- Server license for on-prem analysis and key custody

### 7. Ask (15 sec)

Raising [amount] for engineering scale, enterprise features, and GTM. 30-minute demo available this week.

---

## Objection Handlers

### “We already have IBM Developer for z/OS.”

IDz is a capable host-connected IDE. RELIQ is optimized for **estate understanding**: local indexing, dependency graphs, and citation-backed investigation without waiting on host agents. Teams can use RELIQ for discovery and impact analysis even if IDz remains for compile-debug workflows.

### “Our developers use Copilot / Cursor.”

Generic assistants search text similarity. They do not model **CALL graphs, JCL PROC expansion, or dataset dependencies**. RELIQ’s Graph RAG traverses relationships — “what jobs write this dataset?” is a graph question, not a grep question.

### “Mainframes are dying.”

Mainframe MIPS consumption and modernization spend say otherwise. The risk is not that mainframes disappear overnight — it is that **knowledge disappears** while systems keep running. RELIQ addresses the knowledge cliff directly.

### “We cannot send code to an AI cloud.”

You do not have to. RELIQ indexes and analyzes locally. Thin-client mode keeps LLM keys and proprietary engines on **your** server. No vendor cloud required.

### “AI hallucinates.”

RELIQ is designed for evidence. Retrieval assembles structured context from the graph; prompts enforce citations; the UI renders clickable sources. Uncertainty is displayed — not hidden. This is investigation software, not a creative writing tool.

### “How is this different from documentation tools?”

Documentation goes stale the day after it is written. RELIQ rebuilds the graph from source on index, supports developer feedback into the cache, and answers ad-hoc questions documentation never anticipated.

---

## Live Demo Script (30 minutes)

### Setup (pre-demo)

- Open RELIQ with a indexed estate (e.g., AWS Mainframe Modernization CardDemo)
- Confirm estate build complete and RAG status visible
- Optional: OpenAI key configured for full semantic RAG

### Act 1 — The estate (5 min)

1. Show Welcome / project registration — “Point at a folder, not a mainframe connection”
2. Open file tree — COBOL, JCL, copybooks grouped by type
3. State file count and index fingerprint in status bar

**Talk track:** “RELIQ knows what is in the estate before we ask a single question.”

### Act 2 — The graph (8 min)

1. Open Dependency Explorer — entry program or high-centrality node
2. Switch Guide vs Expert mode; demonstrate progressive expand (+N)
3. Click a program — show brief panel and dependencies
4. Optional: switch to JCL / COBOL flow view in editor

**Talk track:** “This is deterministic — not an LLM drawing a diagram.”

### Act 3 — Investigation (10 min)

1. Open Investigation Workspace
2. Ask: “Which programs have the most impact in this project?” or “What business logic calculates interest?”
3. Show structured answer blocks and evidence cards
4. **Click a citation** — file opens in editor; graph centers on program
5. Ask a follow-up impact question

**Talk track:** “Every claim has a path back to source. That is what makes this deployable in regulated environments.”

### Act 4 — Enterprise story (5 min)

1. Show Settings — connection profiles, AI configuration
2. Mention thin-client + RELIQ Server deployment
3. Walk roadmap: RBAC, audit, collaboration

**Talk track:** “Pilot locally today. Scale to on-prem server when security reviews require it.”

### Close (2 min)

- Recap: Understand before you change
- CTA: Pilot on their estate · Introduce SI partner · Next meeting with security architect

---

## SEO & Open Graph (Homepage)

**Title tag:** RELIQ — AI-Native Mainframe Investigation Platform | Understand Before You Change

**Meta description:** RELIQ indexes COBOL and JCL estates locally, maps dependencies as a property graph, and answers investigation questions with Graph RAG and clickable citations. Book a demo.

**OG title:** RELIQ — Engineering the Future of Legacy Systems

**OG description:** The Investigation Workspace for IBM mainframe estates. Local-first. Graph-native. Evidence-backed AI.

**Keywords (natural use only):** mainframe modernization, COBOL IDE, JCL analysis, dependency graph, Graph RAG, application understanding, z/OS developer tools, legacy system investigation

---

# Part D — Build Notes for the Website Team

## Recommended Site Map

```
/                 Home (hero + problem + solution + product snapshot + proof + CTA)
/product          Deep product tour (5 modules)
/how-it-works     4-stage pipeline + diagram
/enterprise       Deployment, security, on-prem server
/pricing          Tier narrative + FAQ
/developers       Stack, why pay, docs link
/partners         SI channel story
/about            Investor narrative + roadmap honesty
/contact          Demo request form
```

Single-page alternative: Home contains all sections as anchored scroll; `/product` and `/enterprise` remain separate for SEO.

## Section Order (conversion-optimized)

1. Hero — brand + one promise + demo CTA
2. Problem — pain identification
3. Solution — Investigation Workspace positioning
4. Product visual — graph + chat screenshot
5. How it works — 4 stages (builds credibility)
6. Enterprise / security — removes blocker for CIO
7. Pricing framework — qualifies leads
8. Developer / partner — captures secondary personas
9. Final CTA band

## Asset Checklist

| Asset | Description | Source |
|-------|-------------|--------|
| Hero screenshot | Investigation + graph side by side | Capture from desktop app |
| Graph close-up | Dependency Explorer with expand affordance | Capture from CardDemo |
| Citation click | Chat answer with file path link | Capture from investigation |
| Splash frame | Dark/gold branded entry | Capture splash screen |
| Architecture diagram | 4-stage pipeline | Use Mermaid from this doc |
| Stack diagram | Tauri / Rust / React | Adapt from ProductOverview |
| Terminal shot | TN3270 in shell | Optional — shows full IDE |

**Do not use:** Stock photos of “diverse team at laptop,” generic server room images, purple AI brain illustrations.

## Motion & Interaction Notes

- **Hero:** Slow parallax on product screenshot; gold line accent animates once on load
- **Graph section:** Subtle node-pulse loop on dependency screenshot (or embedded Lottie from export)
- **How it works:** Step indicators advance on scroll (4 stages)
- **CTA buttons:** Magnetic hover optional; no excessive bounce
- **Avoid:** Floating particles, gradient mesh backgrounds, typing-effect buzzwords

## Conversion Goals

| Goal | Mechanism |
|------|-----------|
| Book demo | Primary CTA every viewport; Calendly or form |
| Early access | Email capture for waitlist |
| Investor deck | Separate `/about` CTA; gated PDF |
| Partner inquiry | `/partners` form |
| Developer eval | Link to docs + preview request |

## Design Anti-Patterns (hard rules)

- Do not overpower RELIQ brand with a generic headline in the hero
- Do not use card grids in the hero viewport
- Do not place stats, testimonials, and pricing in the first screen
- Do not use purple-on-white “AI startup” palette
- Do not invent customer logos or revenue numbers

## Launch Checklist

- [ ] Replace pricing placeholders with real numbers
- [ ] Add real contact email and demo scheduling link
- [ ] Legal pages (Privacy, Terms) stubbed
- [ ] OG image exported (1200×630, dark/gold brand)
- [ ] Analytics on CTA clicks
- [ ] Mobile: hero stacks brand → headline → CTA → image (image full-bleed below fold)

---

## Appendix — RELIQ Philosophy (for About page long copy)

### The 5 Rules of RELIQ

1. **Never optimize for code generation. Optimize for understanding.**
2. **The AI should think like the best senior developer on the team.**
3. **Answer WHY before HOW.**
4. **Every AI answer must include evidence. Never answer “I think.”**
5. **Never hide uncertainty. Display confidence scores.**

### What buyers are really purchasing

| Buyer fear | RELIQ answer |
|------------|--------------|
| “We will break production” | Impact graphs and cited investigations before edits |
| “Our experts are leaving” | Estate knowledge encoded in index + graph + chat |
| “AI is not trustworthy” | Citations, graph retrieval, local execution |
| “Security will block cloud AI” | Local-first; on-prem server option |
| “Modernization stalls in discovery” | Index + investigate in days, not quarters |

---

*Document version: 1.0 — July 2026*
*Sources: README.md, ProductOverview.md, ApplicationUnderstandingPlatform.md, Roadmap.md, Deployment.md*
*Maintainer: Update pricing, traction, and ask sections before public launch.*
