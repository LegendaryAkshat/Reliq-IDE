import { useQuery, useQueryClient } from "@tanstack/react-query";

import { useVirtualizer } from "@tanstack/react-virtual";

import { ChevronDown, ChevronRight, Loader2 } from "lucide-react";

import { useRef, useState } from "react";

import { api } from "@/api/client";

import { AICard } from "@/design-system/AICard";

import { ShellPanels } from "@/design-system/ShellPanels";

import { PanelSection } from "@/design-system/WorkspaceBackground";

import { ProgressRing, StatusBadge } from "@/design-system/StatusBadge";

import { Button } from "@/design-system/Button";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { showToast } from "@/lib/toast";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";



function Pipeline({ counts }: { counts: Record<string, number> }) {

  const stages = [

    { key: "queued", label: "Queued", color: "bg-cx-muted/40" },

    { key: "running", label: "Running", color: "bg-interactive", pulse: true },

    { key: "output", label: "Output", color: "bg-cx-accent/60" },

    { key: "completed", label: "Completed", color: "bg-cx-success/60" },

    { key: "archived", label: "Archive", color: "bg-cx-muted/30" },

  ];

  return (

    <div className="flex items-center gap-1 border-b border-white/[0.06] bg-surface-raised/30 px-6 py-4 overflow-x-auto">

      {stages.map((s, i) => (

        <div key={s.key} className="flex items-center gap-1 shrink-0">

          <div className="flex min-w-[88px] flex-col items-center rounded-xl border border-white/[0.04] bg-surface-card px-4 py-3">

            <div className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">{s.label}</div>

            <div className="mt-2 flex items-center gap-1.5">

              {["queued", "running", "output"].includes(s.key) ? (

                Array.from({ length: Math.min(3, counts[s.key] ?? 0) || 1 }).map((_, j) => (

                  <span key={j} className={cn("h-2.5 w-2.5 rounded-full", s.color, s.pulse && "animate-pulse-soft shadow-[0_0_8px_rgba(34,211,238,0.4)]")} />

                ))

              ) : (

                <span className="text-lg font-semibold tracking-tight text-cx-text">{counts[s.key] ?? 0}</span>

              )}

            </div>

          </div>

          {i < stages.length - 1 && (

            <ChevronRight size={18} className="mx-1 text-cx-muted/30" />

          )}

        </div>

      ))}

    </div>

  );

}



export function JobExplorerWorkspace() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;

  const selectedJobId = useWorkspaceStore((s) => s.selectedJobId);

  const setSelectedJobId = useWorkspaceStore((s) => s.setSelectedJobId);

  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);

  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);

  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);

  const [expanded, setExpanded] = useState<string | null>(null);
  const parentRef = useRef<HTMLDivElement>(null);
  const qc = useQueryClient();

  const { data, isLoading } = useQuery({

    queryKey: ["jobs", projectId],

    queryFn: () => api.jobsExplorer(projectId),

    enabled: !!projectId,

    refetchInterval: 15000,

  });



  const jobs = (data?.jobs ?? []) as Record<string, unknown>[];

  const filtered = jobs;

  const selected = jobs.find((j) => j.job_id === selectedJobId) ?? jobs[0];
  const selectedId = String(selected?.job_id ?? "");

  const { data: spoolData } = useQuery({
    queryKey: ["spool", projectId, selectedId],
    queryFn: () => api.jobSpool(projectId, selectedId),
    enabled: !!projectId && !!selectedId,
  });

  async function handleRerun() {
    if (!selectedId) return;
    try {
      const res = await api.jobRerun(projectId, selectedId);
      showToast(res.message, "success");
      qc.invalidateQueries({ queryKey: ["jobs", projectId] });
    } catch (e) {
      showToast(e instanceof Error ? e.message : "Re-run failed", "error");
    }
  }



  const rowVirtualizer = useVirtualizer({

    count: filtered.length,

    getScrollElement: () => parentRef.current,

    estimateSize: () => 44,

    overscan: 8,

  });



  const left = (

    <div className="flex h-full flex-col overflow-hidden">

      <div className="border-b border-white/[0.06] px-4 py-3 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Job Queue</div>

      <div className="flex-1 overflow-auto p-2 space-y-1">

        {["running", "queued", "failed", "completed", "scheduled"].map((group) => {

          const items = jobs.filter((j) => j.status === group);

          return (

            <PanelSection key={group} title={group}>

              {items.slice(0, 5).map((j) => (

                <button

                  key={String(j.job_id)}

                  type="button"

                  onClick={() => setSelectedJobId(String(j.job_id))}

                  className={cn(

                    "mb-1 flex w-full items-center gap-2 rounded-xl border px-3 py-2.5 text-left text-xs transition-all",

                    selectedJobId === j.job_id ? "border-white/20 bg-white/[0.06]" : "border-white/[0.06] hover:border-white/15",

                  )}

                >

                  <ProgressRing value={Number(j.progress ?? 0)} size={24} />

                  <div className="min-w-0 flex-1">

                    <div className="truncate font-mono font-medium">{String(j.job_id)}</div>

                    <div className="text-[10px] text-cx-muted">{String(j.owner)} · RC {String(j.return_code)}</div>

                  </div>

                  <StatusBadge status={String(j.status)} />

                </button>

              ))}

            </PanelSection>

          );

        })}

      </div>

    </div>

  );



  const center = (

    <div className="flex h-full flex-col min-h-0">

      <Pipeline counts={(data?.pipeline ?? {}) as Record<string, number>} />

      <div className="sticky top-0 z-10 grid grid-cols-8 gap-2 border-b border-white/[0.06] bg-surface-raised px-4 py-2.5 text-[10px] font-semibold uppercase tracking-wider text-cx-muted">

        <span>Status</span><span className="col-span-2">Job</span><span>Owner</span><span>Class</span><span>Duration</span><span>RC</span><span>AI Insight</span>

      </div>

      {isLoading ? (

        <div className="flex flex-1 items-center justify-center"><Loader2 className="animate-spin text-cx-muted" /></div>

      ) : (

        <div ref={parentRef} className="flex-1 overflow-auto">

          <div style={{ height: rowVirtualizer.getTotalSize(), position: "relative" }}>

            {rowVirtualizer.getVirtualItems().map((vRow) => {

              const j = filtered[vRow.index];

              const jid = String(j.job_id);

              const isExp = expanded === jid;

              const isSelected = selectedJobId === jid;

              return (

                <div key={jid} style={{ position: "absolute", top: vRow.start, left: 0, right: 0, height: vRow.size }} className="border-b border-white/[0.03]">

                  <button

                    type="button"

                    onClick={() => { setSelectedJobId(jid); setExpanded(isExp ? null : jid); }}

                    className={cn(

                      "grid w-full grid-cols-8 gap-2 px-4 py-2.5 text-left text-xs transition-colors hover:bg-white/[0.03]",

                      isSelected && "bg-white/[0.06]",

                    )}

                  >

                    <span><StatusBadge status={String(j.status)} /></span>

                    <span className="col-span-2 flex items-center gap-1.5 font-mono font-medium truncate">

                      {isExp ? <ChevronDown size={12} className="text-cx-text" /> : <ChevronRight size={12} />}

                      {jid}

                    </span>

                    <span className="text-cx-muted">{String(j.owner)}</span>

                    <span>{String(j.class)}</span>

                    <span className="font-mono">{String(j.elapsed)}</span>

                    <span className={Number(j.return_code) > 0 ? "text-cx-danger font-medium" : "text-cx-success"}>{String(j.return_code)}</span>

                    <span className="truncate text-cx-muted">{String(j.ai_insight)}</span>

                  </button>

                  {isExp && (

                    <div className="grid grid-cols-2 gap-3 border-t border-white/[0.04] bg-surface-raised/20 px-8 py-4 text-xs text-cx-muted animate-slide-up">

                      <div>Spool files: {String(j.spool_count)}</div>

                      <div>Programs: {String(j.programs_executed)}</div>

                      <div>Datasets: {String(j.datasets_touched)}</div>

                      <div>Warnings: {String(j.warnings)} · Errors: {String(j.errors)}</div>

                      <AICard title="AI Summary" confidence={84} className="col-span-2">{String(j.ai_insight)}</AICard>

                    </div>

                  )}

                </div>

              );

            })}

          </div>

        </div>

      )}

    </div>

  );



  const right = selected ? (

    <div className="flex h-full flex-col gap-3 overflow-auto p-4">

      <SectionLabel>Job Analyst</SectionLabel>

      <AICard title="Selected Job" confidence={90} timestamp="live">{String(selected.job_id)} · {String(selected.status)}</AICard>

      <AICard title="Failure Summary" confidence={78}>

        {Number(selected.return_code) > 0 ? `Return code ${selected.return_code} detected.` : "No failures detected."}

      </AICard>

      <AICard title="Recommendations" confidence={85}>{String(selected.ai_insight)}</AICard>

      <div className="relative pl-4 pt-2">

        <div className="absolute left-1.5 top-2 bottom-2 w-px bg-white/20" />

        {["Submitted", "Running", "Completed"].map((step, i) => (

          <div key={step} className="relative mb-3 flex items-center gap-2 text-xs">

            <span className={cn("h-2 w-2 rounded-full", i <= 1 ? "bg-interactive" : "bg-white/20")} />

            <span className="text-cx-muted">{step}</span>

          </div>

        ))}

      </div>

      <div className="space-y-1.5">

        {[

          { label: "Open Spool", action: () => { setSelectedJobId(String(selected.job_id)); setActiveWorkspace("spool"); } },

          { label: "Investigate", action: () => setActiveWorkspace("investigation") },

          { label: "Re-run", action: handleRerun },

        ].map(({ label, action }) => (

          <Button key={label} variant="secondary" size="sm" className="w-full justify-start" onClick={action}>{label}</Button>

        ))}

      </div>

    </div>

  ) : null;



  const bottom = (
    <BottomPanelTabs tabs={[{ id: "spool", label: "Spool" }, { id: "messages", label: "Messages" }, { id: "jes", label: "JES Output" }, { id: "deps", label: "Dependencies" }, { id: "ai-notes", label: "AI Notes" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "spool" && (
        <pre className="font-mono text-xs text-cx-muted whitespace-pre-wrap max-h-40 overflow-auto">
          {spoolData?.full_text?.slice(0, 2000) ?? "No spool data."}
        </pre>
      )}
      {bottomTab === "messages" && (
        <ul className="text-xs font-mono space-y-1">
          <li>Warnings: {String(selected?.warnings ?? 0)}</li>
          <li>Errors: {String(selected?.errors ?? 0)}</li>
          <li>Return code: {String(selected?.return_code ?? "—")}</li>
        </ul>
      )}
      {bottomTab === "jes" && (
        <pre className="font-mono text-xs text-cx-muted whitespace-pre-wrap">
          {(spoolData?.sections?.find((s) => s.id === "jes")?.lines ?? []).join("\n") || "No JES output."}
        </pre>
      )}
      {bottomTab === "deps" && (
        <ul className="text-xs font-mono space-y-1">
          <li>Programs executed: {String(selected?.programs_executed ?? "—")}</li>
          <li>Datasets touched: {String(selected?.datasets_touched ?? "—")}</li>
          <li>Spool files: {String(selected?.spool_count ?? "—")}</li>
        </ul>
      )}
      {bottomTab === "ai-notes" && (
        <p className="text-xs text-cx-muted">{String(selected?.ai_insight ?? "No AI notes.")}</p>
      )}
    </BottomPanelTabs>
  );



  return (

    <ShellPanels left={left} center={center} right={right} bottom={bottom} background="jobs" bottomOpen rightOpen />

  );

}


