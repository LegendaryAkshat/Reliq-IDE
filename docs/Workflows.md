# Workflows

End-to-end flows for users and developers verifying the IDE.

## 1. First run

1. Launch app → [Splash](Splash.md) (`/`)
2. Backend ready → [Login](Splash.md) (`/login`) or auto-advance
3. [Welcome](Welcome.md) — register folder → `registerProject`
4. Reindex + estate build (optional auto)
5. Navigate `/workspace` → [Dashboard](workspaces/dashboard.md)

## 2. Analyze dependencies

1. Open [Dependency Graph](workspaces/dependency-graph.md)
2. Confirm Guide mode + vertical layout
3. Click **+N** on expandable node → subgraph merges
4. Collapse branch → graph shrinks
5. Open [NodeInspector](Shell.md) / Program Brief for selected node

## 3. Investigate with AI

1. Open [Investigation](workspaces/investigation.md)
2. Select program via `ProgramNavigator`
3. Ask natural-language question
4. With API key: Graph RAG answer + citations
5. Without key: graph fallback via `chat` endpoint
6. Optional: `agentsExecute` for structured specialist output

## 4. Edit code

1. [Editor](workspaces/editor.md) — open file from tree or Command Palette
2. Edit in Monaco → save (`PUT .../file`)
3. Optional `reindex` from StatusBar
4. Check references bottom panel

## 5. Mainframe connect

1. **Path A:** Splash Direct Connect → `POST /terminal/connect`
2. **Path B:** [Connections](workspaces/connections.md) → save profile → connect
3. [Terminal](workspaces/terminal.md) — xterm session, PF keys

> Live LPAR requires lib3270 path; simulator is default for many actions.

## 6. Compile and jobs

1. [Compile wizard](workspaces/compile.md) — four steps → `jobsSubmit` (mock)
2. [Job Explorer](workspaces/jobs.md) — view job list (partial mock)
3. [Spool Viewer](workspaces/spool.md) — inspect output for selected job

## 7. Knowledge feedback loop

1. [Knowledge Base](workspaces/knowledge-base.md) — review inventory
2. Submit feedback → `POST .../knowledge/feedback`
3. Reindex / rebuild estate
4. Export Neo4j Cypher if needed

## Verification checklist

### Core analysis (no mainframe)

- [ ] Register project → reindex → estate build → dashboard populated
- [ ] Viewer opens COBOL/JCL with flow graph
- [ ] Chat returns graph-aware answer without API key
- [ ] Dependency graph expand/collapse works

### Mainframe (when adapter available)

- [ ] Splash or Connection Manager connect → terminal status connected
- [ ] Job Explorer spool/rerun against live API
- [ ] Terminal workspace screen updates on Enter/PF keys

See [TODO/implementation-priority.md](../TODO/implementation-priority.md) for P0–P3 backlog.

## Related

- [Testing.md](Testing.md)
- [API.md](API.md)
