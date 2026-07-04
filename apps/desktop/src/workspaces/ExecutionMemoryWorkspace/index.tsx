import { useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Brain, Loader2, Search } from "lucide-react";

import { api } from "@/api/client";
import { ShellPanels } from "@/design-system/ShellPanels";
import { MetricCard } from "@/design-system/MetricCard";
import { PageHeader } from "@/design-system/PageHeader";
import { SectionLabel } from "@/design-system/SectionLabel";
import { StatusChip } from "@/design-system/StatusChip";
import { cn } from "@/lib/utils";
import { useWorkspaceStore } from "@/stores/workspaceStore";

const TABS = ["Overview", "Runs", "Artifacts", "Facts"] as const;

export function ExecutionMemoryWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const [tab, setTab] = useState<(typeof TABS)[number]>("Overview");
  const [artifactSearch, setArtifactSearch] = useState("");
  const [selectedArtifactId, setSelectedArtifactId] = useState<string | null>(null);

  const { data: status, isLoading: statusLoading } = useQuery({
    queryKey: ["memory-status", projectId],
    queryFn: () => api.memoryStatus(projectId),
    enabled: !!projectId,
  });

  const { data: metrics } = useQuery({
    queryKey: ["memory-metrics", projectId],
    queryFn: () => api.memoryMetrics(projectId),
    enabled: !!projectId,
  });

  const { data: runsData, isLoading: runsLoading } = useQuery({
    queryKey: ["memory-runs", projectId],
    queryFn: () => api.memoryRuns(projectId, { limit: tab === "Overview" ? 1 : 50 }),
    enabled: !!projectId && (tab === "Runs" || tab === "Overview"),
  });

  const { data: artifactsData, isLoading: artifactsLoading } = useQuery({
    queryKey: ["memory-artifacts", projectId, artifactSearch],
    queryFn: () => api.memoryArtifacts(projectId, { q: artifactSearch || undefined }),
    enabled: !!projectId && tab === "Artifacts",
  });

  const selectedArtifact = useMemo(() => {
    const list = artifactsData?.artifacts ?? [];
    return list.find((a) => a.artifact_id === selectedArtifactId) ?? list[0] ?? null;
  }, [artifactsData, selectedArtifactId]);

  const reuse = metrics?.reuse;
  const lastRun = runsData?.runs?.[0];

  const left = (
    <div className="p-3">
      {TABS.map((t) => (
        <button
          key={t}
          type="button"
          onClick={() => setTab(t)}
          className={cn(
            "relative block w-full rounded-lg px-3 py-2.5 text-left text-xs font-medium transition-colors",
            tab === t ? "bg-overlay-muted text-cx-text" : "text-cx-muted hover:bg-overlay-hover hover:text-cx-text",
          )}
        >
          {tab === t && (
            <span className="absolute left-0 top-1/2 h-4 w-[2px] -translate-y-1/2 rounded-r bg-overlay-accent" />
          )}
          {t}
        </button>
      ))}
    </div>
  );

  const center = (
    <div className="p-8 overflow-auto animate-fade-in">
      <PageHeader
        title="Execution Memory"
        subtitle="Reuse metrics, execution runs, and execution artifacts"
        actions={<Brain size={20} className="text-cx-muted" />}
      />

      {statusLoading && <Loader2 className="animate-spin text-cx-muted" />}

      {tab === "Overview" && status && (
        <>
          <div className="mb-8 grid grid-cols-2 gap-4 md:grid-cols-4">
            <MetricCard label="Runs" value={String(status.run_count)} />
            <MetricCard label="Execution Artifacts" value={String(status.artifact_count)} />
            <MetricCard label="Reuse Entries" value={String(status.reuse_entry_count)} />
            <MetricCard
              label="Last Reuse Hits"
              value={String(reuse?.cache_hits ?? 0)}
              trend={(reuse?.cache_hits ?? 0) > 0 ? "up" : undefined}
            />
          </div>
          <div className="rounded-xl border border-overlay bg-surface-card p-4 shadow-elevation-2">
            <SectionLabel className="mb-3">Database</SectionLabel>
            <div className="space-y-2 text-sm">
              <div className="flex items-center justify-between gap-4">
                <span className="text-cx-muted">Ready</span>
                <StatusChip status={status.ready ? "healthy" : "unknown"} label={status.ready ? "Ready" : "Pending"} />
              </div>
              <div className="flex items-center justify-between gap-4">
                <span className="text-cx-muted">Migration</span>
                <span className="font-mono text-xs">{status.migration_version ?? "—"}</span>
              </div>
              <div>
                <span className="text-cx-muted">Path</span>
                <p className="mt-1 break-all font-mono text-xs text-cx-text">{status.db_path}</p>
              </div>
              {lastRun && (
                <div className="border-t border-overlay pt-3">
                  <span className="text-cx-muted">Last run</span>
                  <p className="mt-1 font-mono text-xs">{lastRun.execution_id}</p>
                  <p className="text-xs text-cx-muted">{lastRun.created_at}</p>
                </div>
              )}
            </div>
          </div>
        </>
      )}

      {tab === "Runs" && (
        <div className="rounded-xl border border-overlay bg-surface-card overflow-hidden shadow-elevation-2">
          <div className="border-b border-overlay px-4 py-2.5 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">
            Execution Runs
          </div>
          {runsLoading ? (
            <Loader2 className="m-4 animate-spin text-cx-muted" />
          ) : (
            <table className="w-full text-left text-xs">
              <thead className="bg-overlay-subtle text-cx-muted">
                <tr>
                  <th className="px-4 py-2 font-medium">Execution ID</th>
                  <th className="px-4 py-2 font-medium">Plan hash</th>
                  <th className="px-4 py-2 font-medium">Created</th>
                </tr>
              </thead>
              <tbody>
                {(runsData?.runs ?? []).map((run) => (
                  <tr key={run.execution_id} className="border-t border-overlay hover:bg-overlay-subtle">
                    <td className="px-4 py-2 font-mono">{run.execution_id}</td>
                    <td className="px-4 py-2 font-mono text-cx-muted">{run.plan_hash || "—"}</td>
                    <td className="px-4 py-2 text-cx-muted">{run.created_at}</td>
                  </tr>
                ))}
                {!runsData?.runs?.length && (
                  <tr>
                    <td colSpan={3} className="px-4 py-6 text-center text-cx-muted">
                      No execution runs recorded yet.
                    </td>
                  </tr>
                )}
              </tbody>
            </table>
          )}
        </div>
      )}

      {tab === "Artifacts" && (
        <div className="grid gap-4 lg:grid-cols-2">
          <div className="rounded-xl border border-overlay bg-surface-card overflow-hidden shadow-elevation-2">
            <div className="flex items-center gap-2 border-b border-overlay px-4 py-2.5">
              <Search size={14} className="text-cx-muted" />
              <input
                className="w-full bg-transparent text-sm outline-none placeholder:text-cx-muted"
                placeholder="Search execution artifacts…"
                value={artifactSearch}
                onChange={(e) => setArtifactSearch(e.target.value)}
              />
            </div>
            {artifactsLoading ? (
              <Loader2 className="m-4 animate-spin text-cx-muted" />
            ) : (
              <ul className="max-h-[420px] overflow-auto text-xs">
                {(artifactsData?.artifacts ?? []).map((art) => (
                  <li key={art.artifact_id}>
                    <button
                      type="button"
                      onClick={() => setSelectedArtifactId(art.artifact_id)}
                      className={cn(
                        "block w-full border-b border-overlay px-4 py-2.5 text-left hover:bg-overlay-subtle",
                        selectedArtifact?.artifact_id === art.artifact_id && "bg-overlay-muted",
                      )}
                    >
                      <div className="font-medium text-cx-text">{art.artifact_type}</div>
                      <div className="font-mono text-[10px] text-cx-muted">{art.artifact_id}</div>
                    </button>
                  </li>
                ))}
                {!artifactsData?.artifacts?.length && (
                  <li className="px-4 py-6 text-center text-cx-muted">No execution artifacts stored.</li>
                )}
              </ul>
            )}
          </div>
          <div className="rounded-xl border border-overlay bg-surface-card p-4 shadow-elevation-2">
            <SectionLabel className="mb-3">Execution Artifact Detail</SectionLabel>
            {selectedArtifact ? (
              <pre className="max-h-[420px] overflow-auto rounded-lg bg-overlay-subtle p-3 font-mono text-[11px] text-cx-text">
                {JSON.stringify(selectedArtifact, null, 2)}
              </pre>
            ) : (
              <p className="text-sm text-cx-muted">Select an execution artifact to inspect metadata.</p>
            )}
          </div>
        </div>
      )}

      {tab === "Facts" && status && (
        <div className="rounded-xl border border-overlay bg-surface-card p-4 shadow-elevation-2">
          <SectionLabel className="mb-3">Verified Facts by Status</SectionLabel>
          <div className="mb-4 text-sm text-cx-muted">Total facts: {status.fact_count}</div>
          <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
            {Object.entries(status.facts_by_status ?? {}).map(([label, count]) => (
              <MetricCard key={label} label={label} value={String(count)} />
            ))}
            {!Object.keys(status.facts_by_status ?? {}).length && (
              <p className="col-span-full text-sm text-cx-muted">No synthesized facts yet.</p>
            )}
          </div>
        </div>
      )}
    </div>
  );

  return (
    <ShellPanels
      left={left}
      center={center}
      background="investigation"
      rightOpen={false}
    />
  );
}
