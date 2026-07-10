import { Send, Sparkles, Check, X, Trash2 } from "lucide-react";

import { useEffect, useMemo, useRef, useState } from "react";

import { useQuery } from "@tanstack/react-query";

import { api, type AnswerBlock } from "@/api/client";

import { AICard } from "@/design-system/AICard";

import { PanelScrollArea } from "@/design-system/PanelScrollArea";

import { ShellPanels } from "@/design-system/ShellPanels";

import { Button } from "@/design-system/Button";

import { SectionLabel } from "@/design-system/SectionLabel";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { cn } from "@/lib/utils";
import { normalizeFilePath } from "@/lib/normalizeFilePath";
import { ragModeLabel } from "@/lib/ragMode";
import { domainAnswerHeader } from "@/lib/answerBlocks";
import { openEntityInEditor } from "@/lib/workspaceActions";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { showToast } from "@/lib/toast";

import { ChatMessageContent } from "@/components/ChatMessageContent";
import { RetrievalAnswerCards } from "@/components/RetrievalAnswerCards";
import { ProgramNavigator } from "@/components/ProgramNavigator";
import type { InvestigationMessage } from "@/types/investigationChat";

function formatBusinessSearchAnswer(
  query: string,
  blocks: AnswerBlock[],
  ragMode?: string,
): { header: string; blocks: AnswerBlock[] } {
  if (!blocks.length) {
    return {
      header: `No programs matched "${query}" in the knowledge graph.`,
      blocks: [],
    };
  }
  return {
    header: domainAnswerHeader(query, ragMode),
    blocks,
  };
}

function formatImpactSummary(programName: string, data: Record<string, unknown>): string {
  const summary = (data.impact_summary as Record<string, unknown> | undefined) ?? {};
  const total = Number(summary.total ?? summary.total_affected ?? 0);
  const affected = ((data.affected_artifacts as Record<string, unknown>[]) ?? []).slice(0, 5);
  const lines = [
    `Impact analysis for ${programName}: ${total} affected artifact(s).`,
  ];
  if (affected.length) {
    lines.push("Top dependents:");
    for (const item of affected) {
      const name = String(item.name ?? "unknown");
      const kind = String(item.type ?? item.kind ?? "artifact");
      const depth = item.depth != null ? ` (hop ${item.depth})` : "";
      lines.push(`- ${name} [${kind}]${depth}`);
    }
  }
  return lines.join("\n");
}



export function InvestigationWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const activePath = useWorkspaceStore((s) => s.activeTabPath);
  const openTabs = useWorkspaceStore((s) => s.openTabs);
  const graphCenter = useWorkspaceStore((s) => s.graphCenter);
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);
  const investigationPrefill = useWorkspaceStore((s) => s.investigationPrefill);
  const setInvestigationPrefill = useWorkspaceStore((s) => s.setInvestigationPrefill);
  const lastChatSources = useWorkspaceStore((s) => s.lastChatSources);
  const setLastChatSources = useWorkspaceStore((s) => s.setLastChatSources);
  const messages = useWorkspaceStore((s) => s.investigationMessages);
  const setInvestigationMessages = useWorkspaceStore((s) => s.setInvestigationMessages);
  const input = useWorkspaceStore((s) => s.investigationInput);
  const setInvestigationInput = useWorkspaceStore((s) => s.setInvestigationInput);
  const clearInvestigationChat = useWorkspaceStore((s) => s.clearInvestigationChat);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const setSelectedJobId = useWorkspaceStore((s) => s.setSelectedJobId);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const openFile = useWorkspaceStore((s) => s.openFile);
  const rootPath = useWorkspaceStore((s) => s.rootPath);

  const [loading, setLoading] = useState(false);
  const [agentReuse, setAgentReuse] = useState<{
    tasks_reused: number;
    cache_hits: number;
    execution_id: string;
  } | null>(null);
  const [pendingTool, setPendingTool] = useState<string | null>(null);
  const [navSearch, setNavSearch] = useState("");
  const navScrollRef = useRef<HTMLDivElement>(null);
  const chatScrollRef = useRef<HTMLDivElement>(null);

  const activeTab = openTabs.find((t) => t.path === activePath);

  const { data: health } = useQuery({
    queryKey: ["health"],
    queryFn: () => api.health(),
  });

  const { data: ragStatus } = useQuery({
    queryKey: ["rag-status", projectId],
    queryFn: () => api.ragStatus(projectId),
    enabled: !!projectId,
  });

  const ragLabel = ragModeLabel(health, ragStatus);

  const { data: entryData } = useQuery({
    queryKey: ["entry-program", projectId],
    queryFn: () => api.entryProgram(projectId),
    enabled: !!projectId,
  });

  const { data: jobsData } = useQuery({
    queryKey: ["jobs", projectId],
    queryFn: () => api.jobsExplorer(projectId),
    enabled: !!projectId,
  });

  const { data: tree, isLoading: treeLoading } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });

  const { data: inventory } = useQuery({
    queryKey: ["knowledge-inventory", projectId],
    queryFn: () => api.knowledgeInventory(projectId),
    enabled: !!projectId,
  });

  const suggestedActions = useMemo(() => {
    const actions: { label: string; kind: "send" | "search" | "job" | "dependency" | "impact" | "editor"; payload?: string }[] = [];
    const entryName = String(entryData?.program?.name ?? "").replace(/\.[^.]+$/, "").toUpperCase();
    if (entryName) {
      actions.push({
        label: `Trace ${entryName} dependencies`,
        kind: "dependency",
        payload: entryName,
      });
    }
    const jobs = (jobsData?.jobs as Record<string, unknown>[]) ?? [];
    const failed = jobs.find((j) => String(j.status) === "failed") ?? jobs[0];
    if (failed?.name || failed?.id) {
      const jobId = String(failed.name ?? failed.id);
      const prefix = String(failed.status) === "failed" ? "failed " : "";
      actions.push({
        label: `Analyze ${prefix}job ${jobId}`,
        kind: "job",
        payload: jobId,
      });
    }
    if (activeTab) {
      const prog = activeTab.name.replace(/\.[^.]+$/, "").toUpperCase();
      actions.push({
        label: `Find copybook usage in ${prog}`,
        kind: "send",
        payload: `Which copybooks does ${prog} use?`,
      });
      actions.push({
        label: `Run impact on ${prog}`,
        kind: "impact",
        payload: prog,
      });
    } else {
      actions.push({
        label: "Find programs that calculate interest",
        kind: "search",
        payload: "interest calculation",
      });
    }
    if (!actions.length) {
      actions.push(
        {
          label: "Summarize this codebase",
          kind: "send",
          payload: "Give me a high-level summary of this codebase.",
        },
        {
          label: "Find batch job entry points",
          kind: "send",
          payload: "Which JCL jobs are likely batch entry points?",
        },
      );
    }
    return actions.slice(0, 4);
  }, [entryData, jobsData, activeTab]);

  const focus = activeTab
    ? { path: activeTab.path, name: activeTab.name, ext: activeTab.ext, program_name: activeTab.name.replace(/\.[^.]+$/, "").toUpperCase() }
    : undefined;

  function openProgram(program: string) {
    if (openEntityInEditor(tree?.groups, program, "program", openFile)) return;
    setGraphCenter({ kind: "program", name: program.replace(/\.[^.]+$/, "").toUpperCase() });
    setActiveWorkspace("program");
  }

  function openCitation(citation: string, program: string) {
    const fileMatch = citation.match(/^(.+\.(?:cbl|cpy|jcl|CBL|CPY|JCL)):(\d+)$/i)
      ?? citation.match(/^(.+\.(?:cbl|cpy|jcl|CBL|CPY|JCL))$/i);
    if (fileMatch) {
      openPath(fileMatch[1]);
      return;
    }
    const progLine = citation.match(/^([A-Z0-9]+):(\d+)$/i);
    if (progLine) {
      openProgram(progLine[1]);
      return;
    }
    openProgram(program);
  }

  function openPath(path: string) {
    const clean = normalizeFilePath(path, rootPath);
    const name = clean.split(/[/\\]/).pop() ?? clean;
    const ext = name.includes(".") ? name.split(".").pop()!.toLowerCase() : "cbl";
    openFile({ path: clean, name, ext });
  }

  function openSource(source: { kind: string; label: string; detail: string }) {
    if (source.detail && /\.(?:cbl|cob|cobol|cpy|copy|jcl|proc|prc)(?::\d+)?$/i.test(source.detail)) {
      openCitation(source.detail, source.label);
      return;
    }
    openProgram(source.label);
  }

  function blocksToSources(blocks: AnswerBlock[]) {
    return blocks.map((b) => ({
      kind: "program",
      label: b.program,
      detail: b.evidences[0]?.citation ?? "",
      score: b.score,
    }));
  }

  useEffect(() => {
    if (investigationPrefill) {
      setInvestigationInput(investigationPrefill);
      setInvestigationPrefill(null);
    }
  }, [investigationPrefill, setInvestigationPrefill, setInvestigationInput]);

  useEffect(() => {
    const el = chatScrollRef.current;
    if (!el) return;
    el.scrollTop = el.scrollHeight;
  }, [messages.length, loading]);

  async function send(messageOverride?: string) {
    const userMsg = (messageOverride ?? input).trim();
    if (!userMsg || !projectId || loading) return;
    setInvestigationInput("");
    const nextHistory: InvestigationMessage[] = [...messages, { role: "user", content: userMsg }];
    setInvestigationMessages(nextHistory);
    setLoading(true);
    let assistantText = "";
    let answerBlocks: AnswerBlock[] | undefined;
    let answerHeader: string | undefined;
    setInvestigationMessages([...nextHistory, { role: "assistant", content: "" }]);
    try {
      for await (const chunk of api.chatStreamLive(
        projectId,
        userMsg,
        messages.map((m) => ({ role: m.role, content: m.content })),
        focus,
      )) {
        if (chunk.token) {
          assistantText += chunk.token;
          setInvestigationMessages([...nextHistory, { role: "assistant", content: assistantText, answerBlocks, answerHeader }]);
        }
        if (chunk.done) {
          if (chunk.answer_blocks?.length) {
            answerBlocks = chunk.answer_blocks;
            answerHeader = domainAnswerHeader(userMsg, chunk.rag_mode);
            setInvestigationMessages([
              ...nextHistory,
              { role: "assistant", content: assistantText, answerBlocks, answerHeader },
            ]);
          }
          if (chunk.sources) {
            setLastChatSources(chunk.sources);
          } else if (answerBlocks?.length) {
            setLastChatSources(blocksToSources(answerBlocks));
          }
          if (chunk.actions?.length) {
            for (const action of chunk.actions) {
              if (action.type === "open_program") {
                setGraphCenter({ kind: "program", name: action.name });
              }
            }
          }
        }
      }
      try {
        const agentResult = await api.agentsExecute(projectId, {
          capability: "explain",
          query: userMsg,
          input: focus ?? {},
        });
        if (agentResult.completed) {
          setAgentReuse({
            tasks_reused: agentResult.reuse.tasks_reused,
            cache_hits: agentResult.metrics.cache_hits,
            execution_id: agentResult.execution_id,
          });
        }
      } catch {
        /* agent execute is best-effort alongside chat */
      }
    } catch (e) {
      try {
        const fallback = await api.chat(
          projectId,
          userMsg,
          messages.map((m) => ({ role: m.role, content: m.content })),
          focus,
        );
        setInvestigationMessages([
          ...nextHistory,
          {
            role: "assistant",
            content: fallback.answer,
            answerBlocks: fallback.answer_blocks,
            answerHeader: fallback.answer_blocks?.length
              ? domainAnswerHeader(userMsg, fallback.rag_mode)
              : undefined,
          },
        ]);
        if (fallback.sources?.length) setLastChatSources(fallback.sources);
        else if (fallback.answer_blocks?.length) setLastChatSources(blocksToSources(fallback.answer_blocks));
      } catch {
        setInvestigationMessages([
          ...nextHistory,
          { role: "assistant", content: `Error: ${e instanceof Error ? e.message : "Unknown"}` },
        ]);
      }
    } finally {
      setLoading(false);
    }
  }

  async function runBusinessSearch(query: string) {
    if (!projectId || loading) return;
    const userMsg = query.trim();
    if (!userMsg) return;
    const nextHistory = [...messages, { role: "user" as const, content: userMsg }];
    setInvestigationMessages(nextHistory);
    setLoading(true);
    try {
      const res = await api.searchBusinessLogic(projectId, userMsg);
      const answerBlocks = res.answer_blocks ?? [];
      const { header, blocks } = formatBusinessSearchAnswer(userMsg, answerBlocks, res.rag_mode);
      if (!blocks.length) {
        const warnings = res.warnings ?? [];
        const fallback = warnings.length
          ? `${header} ${warnings.join("; ")}`
          : header;
        setInvestigationMessages([...nextHistory, { role: "assistant", content: fallback }]);
        return;
      }
      setInvestigationMessages([
        ...nextHistory,
        {
          role: "assistant",
          content: "",
          answerBlocks: blocks,
          answerHeader: header,
        },
      ]);
      setLastChatSources(blocksToSources(blocks));
    } catch (e) {
      setInvestigationMessages([
        ...nextHistory,
        { role: "assistant", content: `Error: ${e instanceof Error ? e.message : "Search failed"}` },
      ]);
    } finally {
      setLoading(false);
    }
  }

  async function approveTool() {
    const programName = focus?.program_name ?? graphCenter?.name;
    if (!programName) {
      showToast("No program focus for impact analysis", "warning");
      setPendingTool(null);
      return;
    }
    setPendingTool(null);
    setLoading(true);
    try {
      const res = await api.impactAnalysis(projectId, "program", programName);
      const summary = formatImpactSummary(programName, res as Record<string, unknown>);
      setInvestigationMessages([...messages, { role: "assistant", content: summary }]);
      showToast("Impact analysis complete", "success");
    } catch (e) {
      showToast(e instanceof Error ? e.message : "Impact analysis failed", "error");
    } finally {
      setLoading(false);
    }
  }

  function handleSuggestion(action: { label: string; kind: string; payload?: string }) {
    if (action.kind === "job" && action.payload) {
      setSelectedJobId(action.payload);
      setActiveWorkspace("jobs");
      return;
    }
    if (action.kind === "dependency" && action.payload) {
      setGraphCenter({ kind: "program", name: action.payload });
      setActiveWorkspace("dependency");
      return;
    }
    if (action.kind === "search" && action.payload) {
      void runBusinessSearch(action.payload);
      return;
    }
    if (action.kind === "impact" && action.payload) {
      setPendingTool("impact_analysis");
      return;
    }
    const msg = action.payload ?? action.label;
    setInvestigationInput(msg);
    void send(msg);
  }

  const timeline = [
    { step: 1, label: "Parse query", done: true },
    { step: 2, label: "Search knowledge graph", done: true },
    { step: 3, label: "Retrieve context", done: loading },
    { step: 4, label: "Generate answer", done: !loading && messages.length > 0 },
  ];

  function handleNavSelect(item: { kind: string; name: string; path: string; ext: string }) {
    openFile({ path: item.path, name: item.name, ext: item.ext });
    setGraphCenter({ kind: item.kind, name: item.name });
  }

  const entityCount = Number((inventory?.stats as { entity_count?: number } | undefined)?.entity_count ?? 0);
  const focusName = activeTab?.name.replace(/\.[^.]+$/, "").toUpperCase();

  const left = (
    <div className="flex h-full min-h-0 flex-col">
      <div className="shrink-0 space-y-3 border-b border-overlay px-4 py-3">
        <div>
          <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Investigation</h2>
          <p className="mt-1 text-[10px] leading-relaxed text-cx-muted">{ragLabel}</p>
        </div>
        {(activeTab || graphCenter?.name) && (
          <div className="space-y-1.5 rounded-lg border border-interactive/20 bg-interactive/5 px-3 py-2 text-xs">
            {activeTab && (
              <p className="truncate font-mono text-interactive" title={activeTab.path}>
                Focus: {activeTab.name}
              </p>
            )}
            {graphCenter?.name && graphCenter.name !== focusName && (
              <p className="truncate font-mono text-cx-muted">Graph: {graphCenter.name}</p>
            )}
          </div>
        )}
        {entityCount > 0 && (
          <p className="text-[10px] text-cx-muted">
            {entityCount.toLocaleString()} indexed entities in knowledge graph
          </p>
        )}
        <div>
          <div className="mb-1.5 text-[10px] font-semibold uppercase tracking-wider text-cx-muted">Quick prompts</div>
          <ul className="space-y-1">
            {suggestedActions.map((s) => (
              <li key={s.label}>
                <button
                  type="button"
                  onClick={() => handleSuggestion(s)}
                  className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-[11px] text-cx-muted transition-colors hover:bg-overlay-subtle hover:text-interactive"
                >
                  <Sparkles size={11} className="shrink-0 text-interactive/50" />
                  <span className="line-clamp-2">{s.label}</span>
                </button>
              </li>
            ))}
          </ul>
        </div>
      </div>
      <div className="min-h-0 flex-1">
        <ProgramNavigator
          groups={tree?.groups}
          isLoading={treeLoading}
          search={navSearch}
          onSearchChange={setNavSearch}
          activeName={focusName ?? graphCenter?.name}
          activeKind={activeTab ? "program" : graphCenter?.kind}
          onSelect={handleNavSelect}
          scrollRef={navScrollRef}
          embedded
        />
      </div>
    </div>
  );

  const center = (
    <div className="flex h-full flex-col">
      <div className="flex items-center justify-between gap-3 border-b border-overlay bg-surface-panel/90 px-4 py-2 text-xs text-cx-muted backdrop-blur-sm">
        <div>
          <span className="font-medium text-cx-text">{ragLabel}</span>
          {!health?.ai_configured && (
            <span className="ml-2 text-cx-muted">— evidence-ranked retrieval with citations</span>
          )}
        </div>
        {messages.length > 0 && (
          <button
            type="button"
            onClick={clearInvestigationChat}
            className="inline-flex items-center gap-1.5 rounded-md px-2 py-1 text-[10px] text-cx-muted transition-colors hover:bg-overlay-subtle hover:text-cx-text"
          >
            <Trash2 size={12} />
            Clear chat
          </button>
        )}
      </div>
      {agentReuse && (
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-cx-ai/25 bg-cx-ai-muted px-4 py-2 text-xs">
          <span className="text-cx-text">
            Execution reuse: {agentReuse.tasks_reused} task(s) reused, {agentReuse.cache_hits} cache hit(s)
          </span>
          <button
            type="button"
            onClick={() => setActiveWorkspace("execution-memory")}
            className="font-medium text-cx-ai hover:underline"
          >
            Open Execution Memory
          </button>
        </div>
      )}
      <div ref={chatScrollRef} className="flex-1 overflow-auto p-6 space-y-4">
        {messages.length === 0 && (
          <div className="flex flex-col items-center justify-center py-16 text-center">
            <Sparkles size={32} className="mb-4 text-interactive/40" />
            <p className="text-sm text-cx-muted max-w-md">Ask about programs, dependencies, business logic, or job failures.</p>
          </div>
        )}
        {messages.map((m, i) => (
          <div
            key={i}
            className={cn(
              "max-w-[85%] rounded-2xl px-4 py-3 text-sm leading-relaxed animate-slide-up",
              m.role === "user"
                ? "ml-auto bg-interactive-muted border border-interactive/25 text-cx-text shadow-elevation-1"
                : "mr-8 bg-surface-card border border-overlay text-cx-text/90 shadow-elevation-1",
            )}
          >
            {m.role === "assistant" && m.answerBlocks?.length ? (
              <RetrievalAnswerCards
                blocks={m.answerBlocks}
                header={m.answerHeader}
                onProgramClick={openProgram}
                onCitationClick={openCitation}
              />
            ) : m.role === "assistant" ? (
              <ChatMessageContent
                content={m.content}
                onProgramClick={openProgram}
                onPathClick={openPath}
              />
            ) : (
              <span className="whitespace-pre-wrap">{m.content}</span>
            )}
          </div>
        ))}
        {loading && (
          <div className="flex items-center gap-2 text-xs text-interactive">
            <span className="h-2 w-2 rounded-full bg-interactive animate-pulse-soft" />
            Reasoning…
          </div>
        )}
      </div>
      <div className="border-t border-overlay bg-surface-panel/90 p-4 flex gap-2 backdrop-blur-xl glass-panel">
        <input
          value={input}
          onChange={(e) => setInvestigationInput(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && send()}
          placeholder="Investigate this codebase…"
          className="input-premium flex-1"
        />
        <Button onClick={() => send()} disabled={loading} icon={<Send size={16} />} />
      </div>
    </div>
  );

  const right = (
    <PanelScrollArea outerClassName="h-full min-h-0" className="gap-3 p-4">
      <SectionLabel>Root Cause AI</SectionLabel>
      {pendingTool && (
        <AICard title="Tool Approval Required" confidence={95} className="border-cx-warning/30">
          <p className="text-xs mb-3">Allow AI to run <code className="rounded bg-overlay-subtle px-1 py-0.5 font-mono text-interactive">{pendingTool}</code> on current focus?</p>
          <div className="flex gap-2">
            <Button variant="approval" size="sm" onClick={approveTool} icon={<Check size={12} />}>Approve</Button>
            <Button variant="reject" size="sm" onClick={() => setPendingTool(null)} icon={<X size={12} />}>Deny</Button>
          </div>
        </AICard>
      )}
      <AICard title="AI Timeline" confidence={92}>
        <ul className="relative space-y-0 pl-4">
          <div className="absolute left-[7px] top-2 bottom-2 w-px bg-interactive/20" />
          {timeline.map((t) => (
            <li key={t.step} className="relative flex items-center gap-3 py-2 text-xs">
              <span className={cn(
                "relative z-10 h-3.5 w-3.5 rounded-full border-2",
                t.done ? "border-interactive bg-interactive shadow-[0_0_8px_color-mix(in_srgb,var(--color-interactive)_40%,transparent)]" : "border-overlay-strong bg-surface-panel",
              )} />
              {t.label}
            </li>
          ))}
        </ul>
      </AICard>
      <AICard title="Suggested Actions" confidence={80} subtitle={ragLabel}>
        {!health?.ai_configured && (
          <p className="text-[10px] text-cx-warning mb-2">
            {ragLabel}.{" "}
            <button type="button" className="underline hover:text-cx-text" onClick={() => setActiveWorkspace("settings")}>
              Configure AI in Settings
            </button>
          </p>
        )}
        <ul className="text-xs space-y-2 text-cx-muted">
          {suggestedActions.map((s) => (
            <li key={s.label}>
              <button
                type="button"
                onClick={() => handleSuggestion(s)}
                className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 hover:bg-overlay-subtle cursor-pointer transition-colors hover:text-interactive text-left"
              >
                <Sparkles size={11} className="text-interactive/50 shrink-0" /> {s.label}
              </button>
            </li>
          ))}
        </ul>
        {lastChatSources.length > 0 && (
          <div className="mt-4 border-t border-overlay-strong pt-3">
            <div className="text-[10px] uppercase text-cx-muted mb-2">Sources</div>
            {lastChatSources.map((s, i) => (
              <button
                key={i}
                type="button"
                className="block w-full text-left text-[10px] font-mono py-1 hover:text-interactive"
                onClick={() => openSource(s)}
              >
                {s.kind}: {s.label}
              </button>
            ))}
          </div>
        )}
      </AICard>
    </PanelScrollArea>
  );

  const bottom = (
    <BottomPanelTabs tabs={[{ id: "context", label: "Context" }, { id: "sources", label: "Sources" }, { id: "activity", label: "Activity" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "context" && (
        <div className="text-xs text-cx-muted space-y-1">
          <p>Project: <span className="font-mono text-interactive">{projectId}</span></p>
          {activeTab && <p>Focus file: <span className="font-mono">{activeTab.path}</span></p>}
          {graphCenter && <p>Graph center: <span className="font-mono">{graphCenter.name}</span></p>}
        </div>
      )}
      {bottomTab === "sources" && (
        <ul className="space-y-1 text-xs font-mono">
          {lastChatSources.map((s, i) => (
            <li key={i}>
              <button
                type="button"
                onClick={() => openSource(s)}
                className="block w-full rounded px-2 py-1 text-left hover:bg-overlay-subtle hover:text-interactive"
              >
                {s.kind}: {s.label} — {s.detail}
              </button>
            </li>
          ))}
          {!lastChatSources.length && <li className="text-cx-muted">Sources appear after AI responses.</li>}
        </ul>
      )}
      {bottomTab === "activity" && (
        <p className="text-xs text-cx-muted">{messages.length} messages · {loading ? "reasoning in progress" : "session idle"}</p>
      )}
    </BottomPanelTabs>
  );

  return (
    <ShellPanels
      left={left}
      center={center}
      right={right}
      bottom={bottom}
      background="investigation"
      bottomOpen
      rightOpen
      leftDefaultSize={24}
    />
  );
}
