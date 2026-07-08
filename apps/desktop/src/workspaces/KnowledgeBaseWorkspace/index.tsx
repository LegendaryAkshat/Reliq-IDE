import { useMutation, useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { Loader2, Database, Download } from "lucide-react";
import { api } from "@/api/client";
import { ShellPanels } from "@/design-system/ShellPanels";
import { AICard } from "@/design-system/AICard";
import { Card } from "@/design-system/Card";
import { PageHeader } from "@/design-system/PageHeader";
import { Button } from "@/design-system/Button";
import { DataTable } from "@/design-system/DataTable";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/design-system/Select";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { downloadText, showToast } from "@/lib/toast";
import { cn } from "@/lib/utils";

const TABS = ["Inventory", "Graph", "Impact", "Feedback", "Neo4j"] as const;

export function KnowledgeBaseWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const [tab, setTab] = useState<(typeof TABS)[number]>("Inventory");
  const [impactName, setImpactName] = useState("");
  const [impactType, setImpactType] = useState("program");
  const [feedbackNote, setFeedbackNote] = useState("");

  const { data: inventory, isLoading: invLoading } = useQuery({
    queryKey: ["kb-inventory", projectId],
    queryFn: () => api.knowledgeInventory(projectId),
    enabled: !!projectId,
  });

  const { data: graph } = useQuery({
    queryKey: ["estate-graph", projectId],
    queryFn: () => api.estateGraph(projectId, 500),
    enabled: !!projectId && tab === "Graph",
  });

  const { data: feedbackList, refetch: refetchFeedback } = useQuery({
    queryKey: ["kb-feedback", projectId],
    queryFn: () => api.knowledgeFeedback(projectId),
    enabled: !!projectId && tab === "Feedback",
  });

  const impactMutation = useMutation({
    mutationFn: () => api.impactAnalysis(projectId, impactType, impactName),
  });

  const neo4jMutation = useMutation({
    mutationFn: () => api.knowledgeNeo4jExport(projectId),
    onSuccess: (data) => {
      downloadText("estate-neo4j.cypher", String(data.cypher ?? ""));
      showToast("Neo4j Cypher script downloaded", "success");
    },
  });

  const semanticIrMutation = useMutation({
    mutationFn: () => api.buildSemanticIr(projectId),
    onSuccess: (data) => {
      showToast(`Semantic IR built — ${data.ir_count ?? 0} entries`, "success");
    },
    onError: (e) => showToast(e instanceof Error ? e.message : "Build failed", "error"),
  });

  const impactRows = ((impactMutation.data as { affected_artifacts?: Record<string, unknown>[] } | undefined)?.affected_artifacts ?? []).slice(0, 50);

  const feedbackMutation = useMutation({
    mutationFn: () =>
      api.knowledgeApplyFeedback(projectId, {
        action: "set_property",
        payload: { id: `program:${impactName.toUpperCase()}`, key: "review_note", value: feedbackNote },
        note: feedbackNote,
      }),
    onSuccess: () => {
      setFeedbackNote("");
      refetchFeedback();
      showToast("Feedback applied", "success");
    },
  });

  const byKind = inventory?.by_kind ?? {};
  const entities = (graph?.entities ?? []) as Record<string, unknown>[];

  const left = (
    <div className="p-3">
      {TABS.map((t) => (
        <button
          key={t}
          type="button"
          onClick={() => setTab(t)}
          className={cn(
            "block w-full rounded-lg px-3 py-2.5 text-left text-xs font-medium transition-colors mb-1",
            tab === t ? "bg-overlay-muted text-cx-text" : "text-cx-muted hover:bg-overlay-hover",
          )}
        >
          {t}
        </button>
      ))}
    </div>
  );

  const center = (
    <div className="h-full overflow-auto p-8 animate-fade-in">
      <PageHeader title="Knowledge Base" subtitle="Estate inventory, graph, impact, feedback, and Neo4j export" />
      {tab === "Inventory" && (
        invLoading ? (
          <Loader2 className="animate-spin text-cx-muted" />
        ) : (
          <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
            {[
              { label: "Entities", value: String((inventory?.stats as Record<string, unknown>)?.entity_count ?? 0) },
              { label: "Edges", value: String(inventory?.edge_count ?? 0) },
              { label: "Files", value: String(inventory?.file_count ?? 0) },
              { label: "Lines", value: String((inventory?.stats as Record<string, unknown>)?.total_lines ?? 0) },
            ].map(({ label, value }) => (
              <Card key={label} padding="md">
                <div className="text-[10px] uppercase text-cx-muted">{label}</div>
                <div className="text-2xl font-semibold mt-1">{value}</div>
              </Card>
            ))}
            <Card padding="md" className="col-span-full">
              <div className="flex items-center justify-between gap-3 mb-3">
                <h3 className="text-xs font-semibold uppercase text-cx-muted">Semantic index</h3>
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => semanticIrMutation.mutate()}
                  disabled={semanticIrMutation.isPending}
                >
                  {semanticIrMutation.isPending ? "Building…" : "Build Semantic IR"}
                </Button>
              </div>
              <p className="text-xs text-cx-muted">Rebuilds business-logic IR used by search and investigation.</p>
            </Card>
            <Card padding="md" className="col-span-full">
              <h3 className="text-xs font-semibold uppercase text-cx-muted mb-3">By kind</h3>
              <div className="flex flex-wrap gap-2">
                {Object.entries(byKind).map(([k, v]) => (
                  <span key={k} className="rounded-full border border-overlay-strong px-3 py-1 text-xs font-mono">{k}: {v}</span>
                ))}
              </div>
            </Card>
          </div>
        )
      )}
      {tab === "Graph" && (
        <DataTable
          columns={[
            { key: "name", header: "Name", render: (row) => <span className="font-mono">{row.name}</span> },
            { key: "kind", header: "Kind", render: (row) => row.kind },
            { key: "id", header: "ID", render: (row) => <span className="text-cx-muted truncate max-w-[200px] block">{row.id}</span> },
          ]}
          data={entities.slice(0, 100).map((e) => ({
            name: String(e.name ?? ""),
            kind: String(e.kind ?? ""),
            id: String(e.id ?? ""),
          }))}
          rowKey={(row) => row.id}
          onRowClick={(row) => {
            setGraphCenter({ kind: row.kind, name: row.name });
            setActiveWorkspace("dependency");
          }}
        />
      )}
      {tab === "Impact" && (
        <div className="max-w-md space-y-4">
          <input value={impactName} onChange={(e) => setImpactName(e.target.value)} placeholder="Program name" className="input-premium font-mono" />
          <Select value={impactType} onValueChange={setImpactType}>
            <SelectTrigger className="w-full">
              <SelectValue placeholder="Artifact type" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="program">Program</SelectItem>
              <SelectItem value="copybook">Copybook</SelectItem>
              <SelectItem value="jcl_job">JCL Job</SelectItem>
            </SelectContent>
          </Select>
          <Button onClick={() => impactName && impactMutation.mutate()} disabled={impactMutation.isPending}>
            Analyze Impact
          </Button>
          {impactMutation.data && (
            <div className="space-y-3">
              <p className="text-xs text-cx-muted">
                {String((impactMutation.data as { impact_summary?: Record<string, unknown> }).impact_summary?.total_affected ?? impactRows.length)} affected artifacts
              </p>
              <DataTable
                columns={[
                  { key: "name", header: "Name", render: (row) => <span className="font-mono">{row.name}</span> },
                  { key: "kind", header: "Kind", render: (row) => row.kind },
                  { key: "depth", header: "Depth", render: (row) => String(row.depth ?? "—") },
                ]}
                data={impactRows.map((a) => ({
                  name: String(a.name ?? a.artifact_name ?? ""),
                  kind: String(a.kind ?? a.artifact_type ?? ""),
                  depth: a.depth ?? a.hop_distance,
                }))}
                rowKey={(row) => `${row.kind}-${row.name}`}
              />
            </div>
          )}
        </div>
      )}
      {tab === "Feedback" && (
        <div className="space-y-4 max-w-lg">
          <textarea value={feedbackNote} onChange={(e) => setFeedbackNote(e.target.value)} placeholder="Review note for entity…" className="input-premium min-h-[80px]" />
          <div className="flex gap-2">
            <input value={impactName} onChange={(e) => setImpactName(e.target.value)} placeholder="Entity name (e.g. PAYROLL)" className="input-premium font-mono flex-1" />
            <Button onClick={() => feedbackNote && impactName && feedbackMutation.mutate()} disabled={feedbackMutation.isPending}>
              Submit
            </Button>
          </div>
          <ul className="text-xs font-mono space-y-1">
            {((feedbackList?.feedback as Record<string, unknown>[]) ?? []).map((f, i) => (
              <li key={i} className="rounded px-2 py-1 bg-overlay-subtle">{String(f.action)} — {String(f.note ?? "")}</li>
            ))}
          </ul>
        </div>
      )}
      {tab === "Neo4j" && (
        <div className="space-y-4">
          <p className="text-sm text-cx-muted">Export estate as Neo4j Cypher script for import into a graph database.</p>
          <Button icon={<Download size={14} />} onClick={() => neo4jMutation.mutate()} disabled={neo4jMutation.isPending}>
            {neo4jMutation.isPending ? "Exporting…" : "Download Cypher Script"}
          </Button>
        </div>
      )}
    </div>
  );

  const right = (
    <div className="p-4">
      <AICard title="Knowledge Graph" confidence={92} tools={["estate", "neo4j"]}>
        <Database size={14} className="inline text-cx-muted mr-1" />
        Deterministic dependency graph — no LLM required for impact analysis.
      </AICard>
    </div>
  );

  return <ShellPanels left={left} center={center} right={right} background="graph" rightOpen />;
}
