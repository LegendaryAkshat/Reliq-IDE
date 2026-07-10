import { useQuery } from "@tanstack/react-query";

import { FileDown, Loader2, Network, Search, Shield, Clock, User } from "lucide-react";

import { useEffect, useMemo, useRef, useState } from "react";

import { api } from "@/api/client";

import { ProgramNavigator } from "@/components/ProgramNavigator";
import { AICard } from "@/design-system/AICard";

import { PanelScrollArea } from "@/design-system/PanelScrollArea";

import { ShellPanels } from "@/design-system/ShellPanels";

import { StatusChip } from "@/design-system/StatusChip";

import { PageHeader } from "@/design-system/PageHeader";

import { Card } from "@/design-system/Card";

import { Button } from "@/design-system/Button";

import { EmptyState } from "@/design-system/EmptyState";
import { Skeleton } from "@/design-system/Skeleton";

import { SectionLabel } from "@/design-system/SectionLabel";

import { MetricCard } from "@/design-system/MetricCard";

import { ReferenceList, mapImpactDependencies, mapImpactDependents } from "@/design-system/ReferenceList";

import { GraphCanvasView } from "@/design-system/graph";
import type { DepthPreset } from "@/stores/graphStore";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { programDocMarkdown, openEntityInEditor } from "@/lib/workspaceActions";

import { downloadText, showToast } from "@/lib/toast";

const CALL_REL_TYPES = new Set(["CALLS", "EXECUTES", "INVOKES"]);

const KIND_TO_NAV_KEY: Record<string, string> = {
  program: "cobol",
  jcl_job: "jcl",
  jcl_proc: "jcl-proc",
};

function riskStatus(risk: string | undefined): string {
  if (risk === "high") return "critical";
  if (risk === "medium") return "warning";
  return "healthy";
}

export function ProgramExplorerWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const selected = useWorkspaceStore((s) => s.selectedEntity);
  const graphCenter = useWorkspaceStore((s) => s.graphCenter);
  const setSelected = useWorkspaceStore((s) => s.setSelectedEntity);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const setPrefilledSearchQuery = useWorkspaceStore((s) => s.setPrefilledSearchQuery);
  const openFile = useWorkspaceStore((s) => s.openFile);

  const [navSearch, setNavSearch] = useState("");
  const navScrollRef = useRef<HTMLDivElement>(null);

  const activeEntity = selected ?? graphCenter;
  const kind = activeEntity?.kind ?? "program";
  const name = activeEntity?.name ?? "";

  const { data: health } = useQuery({
    queryKey: ["health"],
    queryFn: () => api.health(),
  });

  const { data: intel, isLoading, isError, error } = useQuery({
    queryKey: ["program-intel", projectId, kind, name],
    queryFn: () => api.programIntelligence(projectId, kind, name),
    enabled: !!projectId && !!name,
  });

  const { data: entryProgram } = useQuery({
    queryKey: ["entry-program", projectId],
    queryFn: () => api.entryProgram(projectId),
    enabled: !!projectId && !selected,
    staleTime: 60_000,
  });

  const { data: tree, isLoading: treeLoading } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });

  useEffect(() => {
    // #region agent log
    fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix2',hypothesisId:'H',location:'ProgramExplorer/index.tsx:syncFromGraphCenter',message:'sync selected from graphCenter',data:{hasSelected:!!selected,graphCenterName:graphCenter?.name??null},timestamp:Date.now()})}).catch(()=>{});
    // #endregion
    if (selected || !graphCenter?.name) return;
    setSelected(graphCenter);
  }, [selected, graphCenter, setSelected]);

  useEffect(() => {
    // #region agent log
    fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix2',hypothesisId:'H',location:'ProgramExplorer/index.tsx:entryProgramEffect',message:'entry program effect',data:{hasSelected:!!selected,found:entryProgram?.found,programName:entryProgram?.program?.name??null},timestamp:Date.now()})}).catch(()=>{});
    // #endregion
    if (selected || !entryProgram?.found || !entryProgram.program) return;
    const p = entryProgram.program;
    setSelected({ kind: p.kind, name: p.name, id: p.id });
    setGraphCenter({ kind: p.kind, name: p.name, id: p.id });
  }, [entryProgram, selected, setSelected, setGraphCenter]);

  const { data: dashboardData } = useQuery({
    queryKey: ["dashboard", projectId],
    queryFn: () => api.dashboard(projectId),
    enabled: !!projectId,
    staleTime: 60_000,
  });

  const estateEntityCount = Number((dashboardData?.estate as { entity_count?: number })?.entity_count ?? 0);

  const { data: subgraph } = useQuery({
    queryKey: ["subgraph-mini", projectId, kind, name],
    queryFn: () => api.dependencySubgraph(projectId, kind, name, 1),
    enabled: !!projectId && !!name,
  });

  const dependencyRisk = String(intel?.dependency_risk ?? intel?.risk ?? "low");
  const aiConfidence = typeof intel?.ai_confidence === "number" ? intel.ai_confidence : undefined;
  const notIndexed = intel?.indexed === false;

  const impact = intel?.impact as {
    dependencies?: { to_id?: string; to_name: string; to_kind?: string; rel_type?: string }[];
    dependents?: { from_id?: string; from_name: string; from_kind?: string; rel_type?: string }[];
  } | undefined;

  const dependencies = useMemo(() => mapImpactDependencies(impact?.dependencies), [impact?.dependencies]);
  const dependents = useMemo(() => mapImpactDependents(impact?.dependents), [impact?.dependents]);

  const callHierarchy = useMemo(
    () => (impact?.dependencies ?? []).filter((d) => CALL_REL_TYPES.has(String(d.rel_type ?? "").toUpperCase())),
    [impact?.dependencies],
  );

  function scrollToNavSection(sectionKey: string) {
    const el = document.getElementById(`nav-section-${sectionKey}`);
    if (el) {
      el.scrollIntoView({ behavior: "smooth", block: "start" });
    } else {
      navScrollRef.current?.scrollTo({ top: 0, behavior: "smooth" });
    }
  }

  const subsystemLabel = useMemo(() => {
    if (kind === "jcl_proc") return "JCL Procedures";
    if (kind === "jcl_job") return "JCL Jobs";
    return "COBOL Programs";
  }, [kind]);

  const breadcrumbs = useMemo(
    () => [
      { label: "Application", onClick: () => setActiveWorkspace("dashboard") },
      { label: subsystemLabel, onClick: () => scrollToNavSection(KIND_TO_NAV_KEY[kind] ?? "cobol") },
      name,
    ],
    [subsystemLabel, kind, name, setActiveWorkspace],
  );

  const entitySourceFiles = (intel?.entity as { source_files?: string[] } | undefined)?.source_files ?? [];

  function handleOpenRelated() {
    setGraphCenter({ kind, name, id: activeEntity?.id });
    setActiveWorkspace("dependency");
  }

  function handleFindSimilar() {
    setPrefilledSearchQuery(String(intel?.business_purpose ?? name));
    setActiveWorkspace("search");
  }

  function handleGenerateDoc() {
    if (!name) return;
    downloadText(`${name}-documentation.md`, programDocMarkdown(name, intel as Record<string, unknown>));
    showToast("Documentation downloaded", "success");
  }

  function handleGraphSelect(_id: string, nodeKind: string, nodeName: string) {
    setSelected({ kind: nodeKind, name: nodeName });
    setGraphCenter({ kind: nodeKind, name: nodeName });
  }

  function handleOpenNode(_id: string, nodeKind: string, nodeName: string) {
    if (openEntityInEditor(tree?.groups, nodeName, nodeKind, openFile)) {
      setActiveWorkspace("editor");
      showToast(`Opened source for ${nodeName}`, "success");
    } else {
      showToast(`No source file found for ${nodeName}`, "warning");
    }
  }

  function handleReferenceSelect(item: { name: string; kind?: string; id?: string }) {
    setSelected({ kind: item.kind ?? "program", name: item.name, id: item.id });
    setGraphCenter({ kind: item.kind ?? "program", name: item.name, id: item.id });
  }

  function handleNavSelect(item: { kind: string; name: string }) {
    setSelected({ kind: item.kind, name: item.name });
    setGraphCenter({ kind: item.kind, name: item.name });
  }

  const left = (
    <ProgramNavigator
      groups={tree?.groups}
      isLoading={treeLoading}
      search={navSearch}
      onSearchChange={setNavSearch}
      activeName={activeEntity?.name}
      activeKind={activeEntity?.kind}
      onSelect={handleNavSelect}
      scrollRef={navScrollRef}
    />
  );

  const center = !name ? (
    <EmptyState title="Select a program" description="Choose a program from the navigator to view intelligence" />
  ) : isLoading ? (
    <div className="flex h-full items-center justify-center">
      <Loader2 className="animate-spin text-cx-muted" />
    </div>
  ) : isError ? (
    <div className="flex h-full flex-col items-center justify-center gap-3 px-8 text-center">
      <p className="text-sm text-cx-danger">
        {error instanceof Error ? error.message : "Could not load program intelligence."}
      </p>
      <p className="text-xs text-cx-muted">
        The estate may still be building, or {name} is not indexed yet.
      </p>
    </div>
  ) : (
    <PanelScrollArea className="program-explorer-hero gap-5 p-6 animate-fade-in">
      {notIndexed && (
        <Card padding="md" className="border-cx-warning/30 bg-cx-warning/5">
          <p className="text-sm text-cx-text">
            <span className="font-medium">{name}</span> is not in the estate knowledge graph yet. Rebuild the estate
            from the dashboard to calculate dependencies, fan-in/out, and the architecture map.
          </p>
        </Card>
      )}
      <PageHeader
        gradient
        title={name}
        subtitle={
          estateEntityCount > 0
            ? `Analyzing ${estateEntityCount.toLocaleString()} entities · ${String(intel?.business_purpose ?? "")}`
            : String(intel?.business_purpose ?? "")
        }
        breadcrumbs={breadcrumbs}
        actions={
          <StatusChip
            status={riskStatus(dependencyRisk)}
            label={`${dependencyRisk} dependency risk`}
          />
        }
      />

      <Card padding="lg">
        <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
          <MetricCard label="Owner" value={String(intel?.owner ?? "—")} icon={<User size={14} />} />
          <MetricCard label="Modified" value={String(intel?.modified ?? "—").slice(0, 10)} icon={<Clock size={14} />} />
          <MetricCard label="Business Criticality" value={String(intel?.criticality ?? "—")} icon={<Shield size={14} />} />
          <MetricCard
            label="Dependencies"
            value={String(intel?.dependency_count ?? 0)}
            trend={(intel?.fan_out as number) > (intel?.fan_in as number) ? "up" : "neutral"}
            trendLabel={`${intel?.fan_in ?? 0} in · ${intel?.fan_out ?? 0} out`}
          />
        </div>
        <div className="mt-3 grid grid-cols-2 gap-3">
          <MetricCard label="Fan-in" value={String(intel?.fan_in ?? 0)} trend="neutral" trendLabel="inbound edges" />
          <MetricCard
            label="Fan-out"
            value={String(intel?.fan_out ?? 0)}
            trend={(intel?.fan_out as number) > 8 ? "up" : "neutral"}
            trendLabel="outbound edges"
          />
        </div>
      </Card>

      <AICard
        title="Program Summary"
        subtitle={health?.ai_configured ? "AI-assisted estate summary" : "Estate analysis from dependency graph"}
        confidence={aiConfidence}
        tools={health?.ai_configured ? ["semantic"] : ["graph"]}
      >
        <p className="text-sm leading-relaxed">{String(intel?.ai_summary ?? "")}</p>
      </AICard>

      <Card padding="sm" className="h-80 overflow-hidden">
        <div className="flex items-center justify-between border-b border-overlay px-3 py-2">
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Architecture Map</h3>
          <Button variant="ghost" size="sm" className="text-xs text-interactive hover:text-interactive" onClick={handleOpenRelated}>
            Open in Dependency Explorer
          </Button>
        </div>
        <div className="workspace-bg-graph h-[calc(100%-40px)]">
          {!subgraph ? (
            <div className="flex h-full flex-col gap-3 p-4">
              <Skeleton className="h-full w-full" />
            </div>
          ) : (
            <GraphCanvasView
              data={subgraph}
              depth={1 as DepthPreset}
              onDepthChange={() => {}}
              onSelect={handleGraphSelect}
              onOpenNode={handleOpenNode}
              compact
            />
          )}
        </div>
      </Card>
    </PanelScrollArea>
  );

  const right = (
    <PanelScrollArea className="gap-3 p-4">
      <SectionLabel>Program Intelligence</SectionLabel>

      <AICard title="Business Explanation">
        <p className="break-words text-sm leading-relaxed">{String(intel?.business_purpose ?? "—")}</p>
      </AICard>

      <AICard title="Technical Summary">
        <p className="text-sm leading-relaxed">{String(intel?.technical_summary ?? "—")}</p>
      </AICard>

      <AICard title="Risk Assessment">
        <div className="space-y-2 text-sm">
          <p>
            Fan-in: <span className="font-medium text-cx-text">{String(intel?.fan_in ?? 0)}</span>
            {" · "}
            Fan-out: <span className="font-medium text-cx-text">{String(intel?.fan_out ?? 0)}</span>
          </p>
          <StatusChip status={riskStatus(dependencyRisk)} label={`${dependencyRisk} dependency risk`} />
        </div>
      </AICard>

      <div className="space-y-1.5 pt-2">
        <Button variant="secondary" size="sm" className="w-full justify-start hover:border-interactive/30" onClick={handleOpenRelated}>
          <Network size={14} className="mr-2 shrink-0" />
          Open Related Programs
        </Button>
        <Button variant="secondary" size="sm" className="w-full justify-start hover:border-interactive/30" onClick={handleFindSimilar}>
          <Search size={14} className="mr-2 shrink-0" />
          Find Similar Logic
        </Button>
        <Button variant="secondary" size="sm" className="w-full justify-start hover:border-interactive/30" onClick={handleGenerateDoc}>
          <FileDown size={14} className="mr-2 shrink-0" />
          Generate Documentation
        </Button>
      </div>
    </PanelScrollArea>
  );

  const bottom = (
    <BottomPanelTabs
      tabs={[
        { id: "references", label: "References" },
        { id: "hierarchy", label: "Call Hierarchy" },
        { id: "usedby", label: "Used By" },
        { id: "history", label: "Version History" },
        { id: "ai-notes", label: "AI Notes" },
      ]}
      active={bottomTab}
      onChange={setBottomTab}
    >
      {bottomTab === "references" && (
        <ReferenceList
          dependencies={dependencies}
          onSelect={(item) => handleReferenceSelect(item)}
          emptyMessage="No outbound references for this entity."
        />
      )}

      {bottomTab === "usedby" && (
        <ReferenceList
          dependents={dependents}
          onSelect={(item) => handleReferenceSelect(item)}
          emptyMessage="No inbound references for this entity."
        />
      )}

      {bottomTab === "hierarchy" && (
        callHierarchy.length > 0 ? (
          <ul className="space-y-0.5 font-mono text-xs">
            {callHierarchy.map((d, i) => (
              <li key={`${d.to_id ?? d.to_name}-${i}`}>
                <button
                  type="button"
                  className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left transition-colors hover:bg-overlay-subtle"
                  onClick={() => handleReferenceSelect({ name: d.to_name, kind: d.to_kind, id: d.to_id })}
                >
                  <span className="text-cx-muted">└</span>
                  <span className="truncate text-cx-text">{d.rel_type}</span>
                  <span className="text-cx-muted">→</span>
                  <span className="truncate text-interactive">{d.to_name}</span>
                </button>
              </li>
            ))}
          </ul>
        ) : (
          <p className="text-xs text-cx-muted">No call hierarchy edges (CALLS / EXECUTES / INVOKES).</p>
        )
      )}

      {bottomTab === "history" && (
        <div className="space-y-2 text-xs">
          <div className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1.5">
            <span className="text-cx-muted">Last modified</span>
            <span className="font-mono text-cx-text">{String(intel?.modified ?? "—").slice(0, 10)}</span>
            <span className="text-cx-muted">Owner</span>
            <span className="text-cx-text">{String(intel?.owner ?? "—")}</span>
            <span className="text-cx-muted">Primary source</span>
            <span className="truncate font-mono text-cx-text">{entitySourceFiles[0] ?? "—"}</span>
          </div>
        </div>
      )}

      {bottomTab === "ai-notes" && (
        <div className="space-y-2">
          {aiConfidence != null && (
            <p className="text-[11px] font-medium uppercase tracking-wider text-cx-muted">
              Confidence: {aiConfidence}%
            </p>
          )}
          <p className="text-sm leading-relaxed text-cx-text">{String(intel?.ai_summary ?? "")}</p>
        </div>
      )}
    </BottomPanelTabs>
  );

  return (
    <ShellPanels left={left} center={center} right={right} bottom={bottom} background="investigation" bottomOpen rightOpen />
  );
}
