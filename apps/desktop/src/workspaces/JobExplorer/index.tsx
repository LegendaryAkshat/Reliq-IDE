import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";
import { Search, Sparkles } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { api } from "@/api/client";
import { AICard } from "@/design-system/AICard";
import { PanelScrollArea } from "@/design-system/PanelScrollArea";
import { ShellPanels } from "@/design-system/ShellPanels";
import { PanelSection } from "@/design-system/WorkspaceBackground";
import { ProgressRing } from "@/design-system/StatusBadge";
import { StatusChip } from "@/design-system/StatusChip";
import { Button } from "@/design-system/Button";
import { BottomPanelTabs } from "@/shell/BottomPanel";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { showToast } from "@/lib/toast";
import { SectionLabel } from "@/design-system/SectionLabel";
import { PageHeader } from "@/design-system/PageHeader";
import { MetricCard } from "@/design-system/MetricCard";
import { Card } from "@/design-system/Card";
import { SkeletonTable } from "@/design-system/Skeleton";
import { cn } from "@/lib/utils";

const ROW_HEIGHT = 76;
const QUEUE_LIMIT = 5;

const TABLE_GRID =
  "grid grid-cols-[minmax(92px,auto)_minmax(120px,1.4fr)_72px_48px_64px_36px_minmax(160px,2fr)] gap-x-3";

const STATUS_TABLE_LABEL: Record<string, string> = {
  completed: "DONE",
  running: "RUN",
  queued: "QUEUE",
  failed: "FAIL",
  output: "OUT",
  scheduled: "SCH",
};

function jobAiInsight(job: Record<string, unknown>): string {
  const raw = job.ai_insight;
  if (raw != null && String(raw) !== "undefined") return String(raw);
  return "No analyst notes.";
}

function jobConfidence(job: Record<string, unknown>): number | undefined {
  const rc = Number(job.return_code ?? 0);
  const status = String(job.status ?? "");
  if (status === "failed") return Math.max(55, 90 - rc * 2);
  if (status === "running") return 72;
  if (status === "completed") return 88;
  return 75;
}

function Pipeline({
  counts,
  activeFilter,
  onFilter,
}: {
  counts: Record<string, number>;
  activeFilter: string | null;
  onFilter: (key: string | null) => void;
}) {
  const stages = [
    { key: "queued", label: "Queued" },
    { key: "running", label: "Running", pulse: true },
    { key: "output", label: "Output" },
    { key: "completed", label: "Completed" },
    { key: "archived", label: "Archive" },
  ];

  return (
    <div className="relative border-b border-overlay bg-surface-raised/40 px-6 py-3">
      <div className="absolute left-10 right-10 top-1/2 h-px bg-gradient-to-r from-transparent via-overlay-strong to-transparent" />
      <div className="relative flex items-center justify-between gap-2 overflow-x-auto">
        {stages.map((s) => {
          const count = counts[s.key] ?? 0;
          const active = activeFilter === s.key;
          return (
            <button
              key={s.key}
              type="button"
              onClick={() => onFilter(active ? null : s.key)}
              className={cn(
                "flex min-w-[72px] flex-col items-center rounded-lg border px-3 py-2 transition-all",
                active
                  ? "border-interactive/40 bg-interactive/10 shadow-[0_0_12px_rgba(14,165,233,0.15)]"
                  : "border-overlay bg-surface-card/80 hover:border-overlay-strong",
              )}
            >
              <span className="text-[9px] font-semibold uppercase tracking-wider text-cx-muted">{s.label}</span>
              <span
                className={cn(
                  "mt-1 text-lg font-semibold tabular-nums text-cx-text",
                  s.pulse && count > 0 && "text-interactive",
                )}
              >
                {count}
              </span>
              {s.pulse && count > 0 && (
                <span className="mt-1 h-1.5 w-1.5 rounded-full bg-interactive animate-pulse-soft" />
              )}
            </button>
          );
        })}
      </div>
    </div>
  );
}

function timelineSteps(status: string) {
  const order = ["queued", "running", "output", "completed", "failed"];
  const idx = order.indexOf(status);
  return [
    { label: "Submitted", done: idx >= 0 },
    { label: "Running", done: idx >= 1 && status !== "queued" },
    { label: status === "failed" ? "Failed" : "Completed", done: idx >= 3 || status === "failed" },
  ];
}

export function JobExplorerWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const selectedJobId = useWorkspaceStore((s) => s.selectedJobId);
  const setSelectedJobId = useWorkspaceStore((s) => s.setSelectedJobId);
  const openSpoolViewer = useWorkspaceStore((s) => s.openSpoolViewer);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);

  const [queueSearch, setQueueSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState<string | null>(null);
  const parentRef = useRef<HTMLDivElement>(null);
  const qc = useQueryClient();

  useEffect(() => {
    setBottomTab("spool");
  }, [setBottomTab]);

  const { data, isLoading } = useQuery({
    queryKey: ["jobs", projectId],
    queryFn: () => api.jobsExplorer(projectId),
    enabled: !!projectId,
    refetchInterval: 15000,
  });

  const jobs = (data?.jobs ?? []) as Record<string, unknown>[];
  const jesRuntime = String((data as { jes_runtime?: string } | undefined)?.jes_runtime ?? "mock");
  const jesLive = jesRuntime === "live";

  const filtered = useMemo(() => {
    let list = jobs;
    if (statusFilter === "archived") return list;
    if (statusFilter) list = list.filter((j) => j.status === statusFilter || (statusFilter === "queued" && j.status === "scheduled"));
    return list;
  }, [jobs, statusFilter]);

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
    estimateSize: () => ROW_HEIGHT,
    overscan: 10,
  });

  const left = (
    <div className="flex h-full min-h-0 flex-col overflow-hidden">
      <div className="border-b border-overlay p-4">
        <div className="flex items-center justify-between gap-2">
          <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Job Queue</h2>
          <StatusChip
            status={jesLive ? "healthy" : "queued"}
            label={jesLive ? "Live JES" : "Mock"}
          />
        </div>
        <div className="relative mt-2">
          <Search size={14} className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-cx-muted" />
          <input
            value={queueSearch}
            onChange={(e) => setQueueSearch(e.target.value)}
            placeholder="Search jobs…"
            className="input-premium input-premium--icon-left w-full text-xs"
          />
        </div>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto p-2">
        {["running", "queued", "failed", "completed", "scheduled"].map((group) => {
          const items = jobs.filter((j) => {
            if (j.status !== group) return false;
            const id = String(j.job_id ?? "");
            return !queueSearch || id.toLowerCase().includes(queueSearch.toLowerCase());
          });
          if (!items.length) return null;
          const visible = items.slice(0, QUEUE_LIMIT);
          const extra = items.length - visible.length;

          return (
            <PanelSection key={group} title={group}>
              {visible.map((j) => (
                <button
                  key={String(j.job_id)}
                  type="button"
                  onClick={() => setSelectedJobId(String(j.job_id))}
                  className={cn(
                    "mb-1 flex w-full items-center gap-2 rounded-xl border px-3 py-2.5 text-left text-xs transition-all",
                    selectedJobId === j.job_id ? "border-interactive/30 bg-interactive/10" : "border-overlay hover:border-overlay-strong",
                  )}
                >
                  <ProgressRing value={Number(j.progress ?? 0)} size={24} />
                  <div className="min-w-0 flex-1">
                    <div className="truncate font-mono font-medium">{String(j.job_id)}</div>
                    <div className="text-[10px] text-cx-muted">
                      {String(j.owner)} · RC {String(j.return_code)}
                    </div>
                  </div>
                  <span className="shrink-0">
                    <StatusChip status={String(j.status)} />
                  </span>
                </button>
              ))}
              {extra > 0 && <p className="px-2 py-1 text-[10px] text-cx-muted">+{extra} more</p>}
            </PanelSection>
          );
        })}
      </div>
    </div>
  );

  const center = (
    <div className="flex h-full min-h-0 flex-col">
      <div className="shrink-0 border-b border-overlay px-6 py-4">
        <PageHeader title="Job Explorer" subtitle="Batch operations · refreshed every 15s" />
      </div>
      <Pipeline counts={(data?.pipeline ?? {}) as Record<string, number>} activeFilter={statusFilter} onFilter={setStatusFilter} />
      <div
        className={cn(
          "sticky top-0 z-10 border-b border-overlay bg-surface-raised px-4 py-2.5 text-[10px] font-semibold uppercase tracking-wider text-cx-muted",
          TABLE_GRID,
        )}
      >
        <span>Status</span>
        <span>Job</span>
        <span>Owner</span>
        <span>Class</span>
        <span>Duration</span>
        <span>RC</span>
        <span>AI Insight</span>
      </div>
      {isLoading ? (
        <div className="flex-1 p-4">
          <SkeletonTable rows={8} />
        </div>
      ) : filtered.length === 0 ? (
        <div className="flex flex-1 flex-col items-center justify-center px-8 py-16 text-center">
          <p className="text-sm text-cx-muted">No jobs in the estate index yet.</p>
          <p className="mt-2 text-xs text-cx-muted max-w-md">
            Run estate build to populate jobs from JCL entities.
          </p>
        </div>
      ) : (
        <div ref={parentRef} className="min-h-0 flex-1 overflow-y-auto">
          <div style={{ height: rowVirtualizer.getTotalSize(), position: "relative" }}>
            {rowVirtualizer.getVirtualItems().map((vRow) => {
              const j = filtered[vRow.index];
              const jid = String(j.job_id);
              const isSelected = selectedJobId === jid;
              const failed = String(j.status) === "failed";

              return (
                <div
                  key={jid}
                  style={{ position: "absolute", top: vRow.start, left: 0, right: 0, height: ROW_HEIGHT }}
                  className="border-b border-overlay"
                >
                  <button
                    type="button"
                    onClick={() => setSelectedJobId(jid)}
                    className={cn(
                      TABLE_GRID,
                      "h-full w-full items-start px-4 py-2.5 text-left text-xs transition-colors hover:bg-overlay-subtle",
                      isSelected && "border-l-2 border-interactive bg-overlay-muted",
                    )}
                  >
                    <span className="flex min-w-0 self-start">
                      <span className="shrink-0 max-w-full">
                        <StatusChip
                          status={String(j.status)}
                          label={STATUS_TABLE_LABEL[String(j.status).toLowerCase()] ?? String(j.status).slice(0, 4).toUpperCase()}
                        />
                      </span>
                    </span>
                    <span className="min-w-0 self-start truncate font-mono font-medium">{jid}</span>
                    <span className="min-w-0 self-start truncate text-cx-muted">{String(j.owner)}</span>
                    <span className="min-w-0 self-start truncate">{String(j.class)}</span>
                    <span className="min-w-0 self-start truncate font-mono">{String(j.elapsed)}</span>
                    <span
                      className={cn(
                        "min-w-0 self-start font-medium",
                        Number(j.return_code) > 0 ? "text-cx-danger" : "text-cx-success",
                      )}
                    >
                      {String(j.return_code)}
                    </span>
                    <span
                      className={cn(
                        "flex min-w-0 self-start gap-1 text-left leading-snug",
                        failed ? "text-cx-danger/90" : "text-cx-muted",
                      )}
                      title={jobAiInsight(j)}
                    >
                      <Sparkles size={12} className="mt-0.5 shrink-0 text-interactive/50" />
                      <span className="min-w-0 overflow-hidden line-clamp-2">{jobAiInsight(j)}</span>
                    </span>
                  </button>
                </div>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );

  const conf = selected ? jobConfidence(selected) : undefined;
  const steps = selected ? timelineSteps(String(selected.status)) : [];

  const right = selected ? (
    <PanelScrollArea className="gap-3 p-4">
      <SectionLabel>Job Analyst</SectionLabel>
      <div className="grid grid-cols-2 gap-2">
        <MetricCard label="Owner" value={String(selected.owner ?? "—")} />
        <MetricCard label="Class" value={String(selected.class ?? "—")} />
        <MetricCard label="Duration" value={String(selected.elapsed ?? "—")} />
        <MetricCard label="RC" value={String(selected.return_code ?? "0")} />
      </div>
      <AICard title="Selected Job" confidence={conf} timestamp="live">
        {String(selected.job_id)} · {String(selected.status)}
      </AICard>
      <AICard title="Failure Summary" confidence={Number(selected.return_code) > 0 ? 78 : undefined}>
        {Number(selected.return_code) > 0 ? `Return code ${selected.return_code} detected.` : "No failures detected."}
      </AICard>
      <AICard title="Recommendations" confidence={conf}>{jobAiInsight(selected)}</AICard>
      <div className="relative pl-4 pt-2">
        <div className="absolute bottom-2 left-1.5 top-2 w-px bg-overlay-muted" />
        {steps.map((step) => (
          <div key={step.label} className="relative mb-3 flex items-center gap-2 text-xs">
            <span className={cn("h-2 w-2 rounded-full", step.done ? "bg-interactive" : "bg-overlay-muted")} />
            <span className={step.done ? "text-cx-text" : "text-cx-muted"}>{step.label}</span>
          </div>
        ))}
      </div>
      <div className="space-y-1.5">
        <Button variant="secondary" size="sm" className="w-full justify-start" onClick={() => openSpoolViewer(String(selected.job_id))}>
          Open Spool
        </Button>
        <Button variant="secondary" size="sm" className="w-full justify-start" onClick={() => setActiveWorkspace("investigation")}>
          Investigate
        </Button>
        <Button variant="secondary" size="sm" className="w-full justify-start" onClick={handleRerun}>
          Re-run
        </Button>
      </div>
    </PanelScrollArea>
  ) : null;

  const bottom = (
    <BottomPanelTabs
      tabs={[
        { id: "spool", label: "Spool" },
        { id: "messages", label: "Messages" },
        { id: "jes", label: "JES Output" },
        { id: "deps", label: "Dependencies" },
        { id: "ai-notes", label: "AI Notes" },
      ]}
      active={bottomTab}
      onChange={setBottomTab}
    >
      {bottomTab === "spool" && (
        <pre className="min-h-0 overflow-y-auto rounded-lg border border-overlay bg-log-panel p-4 font-mono text-xs leading-relaxed text-cx-success/90 whitespace-pre-wrap">
          {spoolData?.full_text ?? "No spool data."}
        </pre>
      )}
      {bottomTab === "messages" && (
        <div className="grid gap-2 sm:grid-cols-3">
          {[
            { label: "Warnings", value: String(selected?.warnings ?? 0) },
            { label: "Errors", value: String(selected?.errors ?? 0) },
            { label: "Return code", value: String(selected?.return_code ?? "—") },
          ].map(({ label, value }) => (
            <Card key={label} padding="sm">
              <div className="text-[10px] uppercase text-cx-muted">{label}</div>
              <div className="mt-1 font-mono text-sm text-cx-text">{value}</div>
            </Card>
          ))}
        </div>
      )}
      {bottomTab === "jes" && (
        <pre className="min-h-0 overflow-y-auto rounded-lg border border-overlay bg-log-panel p-4 font-mono text-xs text-cx-success/80 whitespace-pre-wrap">
          {(spoolData?.sections?.find((s) => s.id === "jes")?.lines ?? []).join("\n") || "No JES output."}
        </pre>
      )}
      {bottomTab === "deps" && (
        <div className="grid gap-2 sm:grid-cols-3">
          {[
            { label: "Programs executed", value: String(selected?.programs_executed ?? "—") },
            { label: "Datasets touched", value: String(selected?.datasets_touched ?? "—") },
            { label: "Spool files", value: String(selected?.spool_count ?? "—") },
          ].map(({ label, value }) => (
            <Card key={label} padding="sm">
              <div className="text-[10px] uppercase text-cx-muted">{label}</div>
              <div className="mt-1 font-mono text-sm text-cx-text">{value}</div>
            </Card>
          ))}
        </div>
      )}
      {bottomTab === "ai-notes" && (
        <AICard title="AI Analysis" confidence={conf}>
          {selected ? jobAiInsight(selected) : "No AI notes."}
        </AICard>
      )}
    </BottomPanelTabs>
  );

  return (
    <ShellPanels
      left={left}
      center={center}
      right={right}
      bottom={bottom}
      background="jobs"
      bottomOpen
      rightOpen
      leftDefaultSize={18}
      bottomDefaultSize={24}
      rightDefaultSize={24}
    />
  );
}
