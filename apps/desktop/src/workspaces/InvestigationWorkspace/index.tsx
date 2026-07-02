import { Send, Sparkles, Check, X } from "lucide-react";

import { useEffect, useMemo, useState } from "react";

import { useQuery } from "@tanstack/react-query";

import { api } from "@/api/client";

import { AICard } from "@/design-system/AICard";

import { PanelScrollArea } from "@/design-system/PanelScrollArea";

import { ShellPanels } from "@/design-system/ShellPanels";

import { Button } from "@/design-system/Button";

import { SectionLabel } from "@/design-system/SectionLabel";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { cn } from "@/lib/utils";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { showToast } from "@/lib/toast";



interface Message {
  role: "user" | "assistant";
  content: string;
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
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const setSelectedJobId = useWorkspaceStore((s) => s.setSelectedJobId);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);

  const [messages, setMessages] = useState<Message[]>([]);
  const [input, setInput] = useState("");
  const [loading, setLoading] = useState(false);
  const [pendingTool, setPendingTool] = useState<string | null>("impact_analysis");

  const activeTab = openTabs.find((t) => t.path === activePath);

  const { data: health } = useQuery({
    queryKey: ["health"],
    queryFn: () => api.health(),
  });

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

  const suggestedActions = useMemo(() => {
    const actions: { label: string; kind: "send" | "job" | "dependency" | "editor"; payload?: string }[] = [];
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
    } else {
      actions.push({
        label: "Find programs that calculate interest",
        kind: "send",
        payload: "Which programs implement interest calculation?",
      });
    }
    return actions.slice(0, 4);
  }, [entryData, jobsData, activeTab]);

  const focus = activeTab
    ? { path: activeTab.path, name: activeTab.name, ext: activeTab.ext, program_name: activeTab.name.replace(/\.[^.]+$/, "").toUpperCase() }
    : undefined;

  useEffect(() => {
    if (investigationPrefill) {
      setInput(investigationPrefill);
      setInvestigationPrefill(null);
    }
  }, [investigationPrefill, setInvestigationPrefill]);

  async function send(messageOverride?: string) {
    const userMsg = (messageOverride ?? input).trim();
    if (!userMsg || !projectId || loading) return;
    setInput("");
    const nextHistory = [...messages, { role: "user" as const, content: userMsg }];
    setMessages(nextHistory);
    setLoading(true);
    let assistantText = "";
    setMessages([...nextHistory, { role: "assistant", content: "" }]);
    try {
      for await (const chunk of api.chatStream(
        projectId,
        userMsg,
        messages.map((m) => ({ role: m.role, content: m.content })),
        focus,
      )) {
        if (chunk.token) {
          assistantText += chunk.token;
          setMessages([...nextHistory, { role: "assistant", content: assistantText }]);
        }
        if (chunk.done) {
          if (chunk.sources) setLastChatSources(chunk.sources);
          if (chunk.actions?.length) {
            for (const action of chunk.actions) {
              if (action.type === "open_program") {
                setGraphCenter({ kind: "program", name: action.name });
              }
            }
          }
        }
      }
    } catch (e) {
      setMessages([...nextHistory, { role: "assistant", content: `Error: ${e instanceof Error ? e.message : "Unknown"}` }]);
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
      const summary = String((res as { summary?: string }).summary ?? JSON.stringify(res, null, 2));
      setMessages((prev) => [...prev, { role: "assistant", content: `Impact analysis for ${programName}:\n${summary}` }]);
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
    const msg = action.payload ?? action.label;
    setInput(msg);
    void send(msg);
  }

  const timeline = [
    { step: 1, label: "Parse query", done: true },
    { step: 2, label: "Search knowledge graph", done: true },
    { step: 3, label: "Retrieve context", done: loading },
    { step: 4, label: "Generate answer", done: !loading && messages.length > 0 },
  ];

  const left = (
    <div className="p-4 text-xs space-y-3">
      <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Investigation</h2>
      {activeTab && (
        <div className="rounded-lg border border-interactive/20 bg-interactive/5 px-3 py-2 truncate font-mono text-interactive">
          Focus: {activeTab.name}
        </div>
      )}
    </div>
  );

  const center = (
    <div className="flex h-full flex-col">
      <div className="flex-1 overflow-auto p-6 space-y-4">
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
                ? "ml-auto bg-interactive/12 border border-interactive/20 text-cx-text"
                : "mr-8 bg-surface-card border border-overlay text-cx-text/90",
            )}
          >
            {m.content}
          </div>
        ))}
        {loading && (
          <div className="flex items-center gap-2 text-xs text-interactive">
            <span className="h-2 w-2 rounded-full bg-interactive animate-pulse-soft" />
            Reasoning…
          </div>
        )}
      </div>
      <div className="border-t border-overlay bg-surface-panel/80 p-4 flex gap-2 backdrop-blur-md">
        <input
          value={input}
          onChange={(e) => setInput(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && send()}
          placeholder="Investigate this codebase…"
          className="input-premium flex-1"
        />
        <Button onClick={() => send()} disabled={loading} icon={<Send size={16} />} />
      </div>
    </div>
  );

  const right = (
    <PanelScrollArea className="gap-3 p-4">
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
                t.done ? "border-interactive bg-interactive shadow-[0_0_8px_rgba(14,165,233,0.4)]" : "border-overlay-strong bg-surface-panel",
              )} />
              {t.label}
            </li>
          ))}
        </ul>
      </AICard>
      <AICard title="Suggested Actions" confidence={80}>
        {!health?.openai_key_set && (
          <p className="text-[10px] uppercase text-cx-warning mb-2">Graph RAG (no API key)</p>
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
                onClick={() => {
                  if (s.label) setGraphCenter({ kind: s.kind || "program", name: s.label });
                  setActiveWorkspace("program");
                }}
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
            <li key={i} className="rounded px-2 py-1 hover:bg-overlay-subtle">{s.kind}: {s.label} — {s.detail}</li>
          ))}
          {!lastChatSources.length && <li className="text-cx-muted">Sources appear after AI responses.</li>}
        </ul>
      )}
      {bottomTab === "activity" && (
        <p className="text-xs text-cx-muted">{messages.length} messages · {loading ? "reasoning in progress" : "session idle"}</p>
      )}
    </BottomPanelTabs>
  );

  return <ShellPanels left={left} center={center} right={right} bottom={bottom} background="investigation" bottomOpen rightOpen />;
}
