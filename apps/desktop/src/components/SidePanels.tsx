import { useMutation, useQuery } from "@tanstack/react-query";
import { Loader2 } from "lucide-react";
import { useState } from "react";
import { api } from "@/api/client";
import { GraphCanvasView } from "@/design-system/graph";
import { openEntityInEditor } from "@/lib/workspaceActions";
import { showToast } from "@/lib/toast";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import type { DepthPreset } from "@/stores/graphStore";

export function BusinessSearchPanel() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const [query, setQuery] = useState("");
  const mutation = useMutation({
    mutationFn: (q: string) => api.searchBusinessLogic(projectId, q),
  });

  const results = (mutation.data?.results as Record<string, unknown>[]) ?? [];

  return (
    <div className="flex h-full flex-col p-4 animate-fade-in">
      <h2 className="mb-3 text-sm font-semibold uppercase tracking-wider text-cx-muted">Business Search</h2>
      <div className="flex gap-2 mb-4">
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="e.g. interest calculation, eligibility"
          className="flex-1 rounded-lg border border-cx-border bg-cx-bg px-3 py-2 text-sm"
          onKeyDown={(e) => e.key === "Enter" && query && mutation.mutate(query)}
        />
        <button
          type="button"
          onClick={() => query && mutation.mutate(query)}
          disabled={mutation.isPending}
          className="rounded-lg bg-cx-accent px-4 py-2 text-sm font-medium text-cx-bg"
        >
          Search
        </button>
      </div>
      {mutation.isPending && <Loader2 className="animate-spin text-cx-muted" />}
      <ul className="flex-1 overflow-auto space-y-2">
        {results.map((r, i) => (
          <li key={i} className="rounded-lg border border-cx-border bg-cx-raised p-3 text-sm">
            <p className="font-medium text-cx-accent">{String(r.program ?? r.business_rule ?? "—")}</p>
            <p className="text-cx-muted text-xs mt-1">Score: {String(r.score)} · {String(r.confidence_label ?? "")}</p>
          </li>
        ))}
      </ul>
    </div>
  );
}

export function EntryPointsPanel() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const { data, isLoading, refetch } = useQuery({
    queryKey: ["entry-points", projectId],
    queryFn: () => api.findEntryPoints(projectId),
    enabled: !!projectId,
  });

  const items = (data?.entry_points as Record<string, unknown>[]) ?? [];

  return (
    <div className="flex h-full flex-col p-4 animate-fade-in">
      <div className="mb-3 flex items-center justify-between">
        <h2 className="text-sm font-semibold uppercase tracking-wider text-cx-muted">Entry Points</h2>
        <button type="button" onClick={() => refetch()} className="text-xs text-cx-accent">Refresh</button>
      </div>
      {isLoading ? (
        <Loader2 className="animate-spin text-cx-muted" />
      ) : (
        <ul className="flex-1 overflow-auto space-y-2">
          {items.map((ep, i) => (
            <li key={i} className="rounded-lg border border-cx-border p-3 text-sm">
              <p className="font-medium">{String(ep.name ?? ep.program ?? ep.job ?? "—")}</p>
              <p className="text-xs text-cx-muted">{String(ep.kind ?? ep.type ?? "")} · score {String(ep.score ?? "—")}</p>
            </li>
          ))}
          {!items.length && <p className="text-cx-muted text-sm">No entry points found. Build the knowledge base first.</p>}
        </ul>
      )}
    </div>
  );
}

export function GraphExplorerPanel() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const openFile = useWorkspaceStore((s) => s.openFile);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const { data, isLoading } = useQuery({
    queryKey: ["estate-graph", projectId],
    queryFn: () => api.estateGraph(projectId, 150),
    enabled: !!projectId,
  });

  const { data: tree } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });

  function handleOpenNode(_id: string, kind: string, name: string) {
    if (openEntityInEditor(tree?.groups, name, kind, openFile)) {
      setActiveWorkspace("editor");
      showToast(`Opened source for ${name}`, "success");
    } else {
      showToast(`No source file found for ${name}`, "warning");
    }
  }

  const subgraphPayload = data
    ? {
        center: data.entities[0]
          ? {
              id: String(data.entities[0].id),
              kind: String(data.entities[0].kind ?? "program"),
              name: String(data.entities[0].name ?? data.entities[0].id),
              health: "healthy",
              dependency_count: 0,
            }
          : null,
        nodes: data.entities.slice(0, 150).map((e) => ({
          id: String(e.id),
          kind: String(e.kind ?? "program"),
          name: String(e.name ?? e.id),
          health: "healthy",
          dependency_count: 0,
          group: String(e.kind ?? "program"),
        })),
        edges: data.edges.slice(0, 200).map((e) => ({
          from: String(e.from_id),
          to: String(e.to_id),
          rel_type: String(e.rel_type ?? "REFERENCES"),
          label: String(e.rel_type ?? "References"),
        })),
        groups: [],
      }
    : undefined;

  return (
    <div className="flex h-full flex-col animate-fade-in">
      <h2 className="border-b border-cx-border px-4 py-2 text-sm font-semibold text-cx-muted">
        Graph Explorer · {data?.total_entities ?? 0} entities
      </h2>
      <div className="flex-1 min-h-[300px]">
        {isLoading ? (
          <div className="flex h-full items-center justify-center">
            <Loader2 className="animate-spin" />
          </div>
        ) : subgraphPayload ? (
          <GraphCanvasView
            data={subgraphPayload}
            depth={2 as DepthPreset}
            onDepthChange={() => {}}
            onOpenNode={handleOpenNode}
            compact
          />
        ) : (
          <p className="p-4 text-sm text-cx-muted">No graph data.</p>
        )}
      </div>
    </div>
  );
}

export function KnowledgePanel() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const [impactName, setImpactName] = useState("");
  const mutation = useMutation({
    mutationFn: (name: string) => api.impactAnalysis(projectId, "program", name),
  });
  const summary = mutation.data?.impact_summary as Record<string, number> | undefined;

  return (
    <div className="flex h-full flex-col p-4 animate-fade-in">
      <h2 className="mb-3 text-sm font-semibold uppercase tracking-wider text-cx-muted">Impact Analysis</h2>
      <div className="flex gap-2 mb-4">
        <input
          value={impactName}
          onChange={(e) => setImpactName(e.target.value.toUpperCase())}
          placeholder="PROGRAM name"
          className="flex-1 rounded-lg border border-cx-border bg-cx-bg px-3 py-2 text-sm uppercase"
        />
        <button
          type="button"
          onClick={() => impactName && mutation.mutate(impactName)}
          className="rounded-lg bg-cx-accent px-4 text-sm text-cx-bg"
        >
          Analyze
        </button>
      </div>
      {summary && (
        <div className="rounded-lg border border-cx-border bg-cx-raised p-3 text-sm space-y-1">
          <p>Programs: {summary.programs ?? 0}</p>
          <p>Jobs: {summary.jobs ?? 0}</p>
          <p>Copybooks: {summary.copybooks ?? 0}</p>
          <p>Total affected: {summary.total ?? 0}</p>
        </div>
      )}
    </div>
  );
}

export function DashboardPanel() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const { data, isLoading } = useQuery({
    queryKey: ["dashboard", projectId],
    queryFn: () => api.dashboard(projectId),
    enabled: !!projectId,
  });

  if (isLoading) return <Loader2 className="animate-spin m-4" />;

  const estate = (data?.estate as Record<string, unknown>) ?? {};
  const exts = (data?.extensions as Record<string, number>) ?? {};

  return (
    <div className="p-4 space-y-4 animate-fade-in overflow-auto h-full">
      <h2 className="text-sm font-semibold uppercase tracking-wider text-cx-muted">Dashboard</h2>
      <div className="grid grid-cols-2 gap-3">
        <StatCard label="Files" value={String(data?.file_count ?? "—")} />
        <StatCard label="Entities" value={String(estate.entity_count ?? "—")} />
        <StatCard label="Edges" value={String(estate.edge_count ?? "—")} />
        <StatCard label="Lines" value={String(estate.total_lines ?? "—")} />
      </div>
      <div>
        <p className="text-xs text-cx-muted mb-2">By extension</p>
        <ul className="text-sm space-y-1 max-h-48 overflow-auto">
          {Object.entries(exts)
            .sort((a, b) => b[1] - a[1])
            .slice(0, 15)
            .map(([ext, count]) => (
              <li key={ext} className="flex justify-between">
                <span>.{ext || "(none)"}</span>
                <span className="text-cx-muted">{count}</span>
              </li>
            ))}
        </ul>
      </div>
    </div>
  );
}

function StatCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-cx-border bg-cx-raised p-3">
      <p className="text-xs text-cx-muted">{label}</p>
      <p className="text-xl font-semibold text-cx-accent">{value}</p>
    </div>
  );
}
