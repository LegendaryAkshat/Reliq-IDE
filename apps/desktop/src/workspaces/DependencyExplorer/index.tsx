import { useEffect, useMemo, useRef, useState } from "react";

import { useQuery } from "@tanstack/react-query";
import { ChevronLeft, ChevronRight, Loader2, Box } from "lucide-react";

import { api } from "@/api/client";
import { ShellPanels } from "@/design-system/ShellPanels";
import { PanelSection } from "@/design-system/WorkspaceBackground";
import { StatusBadge } from "@/design-system/StatusBadge";
import { EmptyState } from "@/design-system/EmptyState";
import { AICard } from "@/design-system/AICard";
import { Button } from "@/design-system/Button";
import {
  GraphCanvasView,
  depthPresetToApi,
  type GraphCanvasHandle,
  type DepthPreset,
} from "@/design-system/graph";
import { BottomPanelTabs } from "@/shell/BottomPanel";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { useGraphStore } from "@/stores/graphStore";
import { openEntityInEditor } from "@/lib/workspaceActions";
import { showToast } from "@/lib/toast";
import { cn } from "@/lib/utils";

function validGraphCenter(center: { kind?: string; name?: string; id?: string } | null) {
  if (!center?.name?.trim()) return null;
  return center;
}

export function DependencyExplorerWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const graphCenter = useWorkspaceStore((s) => s.graphCenter);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const selectedEntity = useWorkspaceStore((s) => s.selectedEntity);
  const setSelectedEntity = useWorkspaceStore((s) => s.setSelectedEntity);
  const estateBuilding = useWorkspaceStore((s) => s.estateBuilding);
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);
  const openFile = useWorkspaceStore((s) => s.openFile);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const clearSelection = useGraphStore((s) => s.clearSelection);
  const fullscreen = useGraphStore((s) => s.fullscreen);
  const depthPreset = useGraphStore((s) => s.depthPreset);
  const setDepthPreset = useGraphStore((s) => s.setDepthPreset);

  const [leftOpen, setLeftOpen] = useState(true);
  const [bottomOpen, setBottomOpen] = useState(false);
  const graphRef = useRef<GraphCanvasHandle>(null);
  const depth = depthPreset;

  const validCenter = useMemo(() => validGraphCenter(graphCenter), [graphCenter]);

  const { data: tree } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });

  const {
    data: entryProgram,
    isLoading: entryProgramLoading,
    isError: entryProgramError,
    error: entryProgramErr,
  } = useQuery({
    queryKey: ["entry-program", projectId],
    queryFn: () => api.entryProgram(projectId),
    enabled: !!projectId && !validCenter,
    staleTime: 60_000,
  });

  useEffect(() => {
    if (validCenter || !entryProgram?.found || !entryProgram.program) return;
    const p = entryProgram.program;
    setGraphCenter({ kind: p.kind, name: p.name, id: p.id });
    setSelectedEntity({ kind: p.kind, name: p.name, id: p.id });
  }, [entryProgram, validCenter, setGraphCenter, setSelectedEntity]);

  useEffect(() => {
    if (graphCenter && !validCenter) {
      setGraphCenter(null);
    }
  }, [graphCenter, validCenter, setGraphCenter]);

  useEffect(() => {
    if (fullscreen) {
      document.body.style.overflow = "hidden";
    } else {
      document.body.style.overflow = "";
    }
    return () => {
      document.body.style.overflow = "";
    };
  }, [fullscreen]);

  const centerKind = validCenter?.kind ?? "program";
  const centerName = validCenter?.name ?? "";
  const apiDepth = depthPresetToApi(depth);
  const canQuery = !!projectId && !!centerName && !estateBuilding;

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ["subgraph", projectId, centerKind, centerName, apiDepth],
    queryFn: () =>
      api.dependencySubgraph(projectId, centerKind, centerName, apiDepth, {
        maxNodes: apiDepth === 0 ? 500 : undefined,
      }),
    enabled: canQuery,
  });

  function handleOpenSource() {
    const name = selectedEntity?.name ?? centerName;
    const kind = selectedEntity?.kind ?? centerKind;
    if (!name) return;
    if (openEntityInEditor(tree?.groups, name, kind, openFile)) {
      showToast(`Opened source for ${name}`, "success");
    } else {
      showToast(`No source file found for ${name}`, "warning");
    }
  }

  function handleOpenNode(_nodeId: string, kind: string, name: string) {
    if (openEntityInEditor(tree?.groups, name, kind, openFile)) {
      setActiveWorkspace("editor");
      showToast(`Opened source for ${name}`, "success");
    } else {
      showToast(`No source file found for ${name}`, "warning");
    }
  }

  function handleGraphSelect(nodeId: string, kind: string, name: string) {
    setSelectedEntity({ kind, name, id: nodeId });
  }

  function handleGraphRecenter(nodeId: string, kind: string, name: string) {
    setGraphCenter({ kind, name, id: nodeId });
    setSelectedEntity({ kind, name, id: nodeId });
  }

  function handleDepthChange(d: DepthPreset) {
    setDepthPreset(d);
    if (d === 0) {
      showToast("Loading entire application subgraph (capped at 500 nodes)", "info");
    }
  }

  const left = (
    <div className="flex h-full flex-col overflow-hidden">
      <div className="flex items-center justify-between border-b border-overlay px-4 py-3">
        <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Sources</h2>
        <button type="button" onClick={() => setLeftOpen(false)} className="text-cx-muted hover:text-cx-text">
          <ChevronLeft size={14} />
        </button>
      </div>
      <div className="flex-1 overflow-auto">
        <PanelSection title="Current Program">
          <button
            type="button"
            className="w-full rounded-xl border border-overlay-strong bg-overlay-muted px-3 py-2.5 text-left"
            onClick={() => centerName && setGraphCenter({ kind: centerKind, name: centerName, id: validCenter?.id })}
          >
            <div className="flex items-center gap-2">
              <Box size={14} className="text-cx-text" />
              <span className="font-mono text-sm font-medium">
                {centerName || (entryProgramLoading ? "Resolving…" : "No program selected")}
              </span>
            </div>
            {data?.center?.health && (
              <div className="mt-1.5">
                <StatusBadge status={data.center.health} label={data.center.health} />
              </div>
            )}
          </button>
        </PanelSection>
        {(data?.groups ?? []).map((g) => (
          <PanelSection key={g.kind} title={g.kind}>
            <ul className="space-y-0.5">
              {(g.items ?? []).map((item) => (
                <li key={item.id}>
                  <button
                    type="button"
                    onClick={() => {
                      setGraphCenter({ kind: item.kind, name: item.name, id: item.id });
                      setSelectedEntity({ kind: item.kind, name: item.name, id: item.id });
                    }}
                    className="flex w-full items-center justify-between rounded-md px-2 py-1.5 text-left text-xs font-mono transition-colors hover:bg-overlay-hover"
                  >
                    <span className="truncate">{item.name}</span>
                    <span className="text-cx-muted">{item.dependency_count}</span>
                  </button>
                </li>
              ))}
            </ul>
          </PanelSection>
        ))}
      </div>
    </div>
  );

  let centerContent: React.ReactNode;

  if (estateBuilding) {
    centerContent = (
      <div className="flex h-full flex-col items-center justify-center gap-3 text-cx-muted">
        <Loader2 className="animate-spin text-cx-muted" size={32} />
        <p className="text-sm">Indexing estate… graph available when complete.</p>
      </div>
    );
  } else if (!centerName) {
    if (entryProgramLoading) {
      centerContent = (
        <div className="flex h-full flex-col items-center justify-center gap-3 text-cx-muted">
          <Loader2 className="animate-spin text-cx-muted" size={24} />
          <p className="text-sm">Resolving entry program…</p>
        </div>
      );
    } else if (entryProgramError) {
      centerContent = (
        <div className="flex h-full flex-col items-center justify-center gap-2 px-8 text-center">
          <p className="text-sm text-cx-danger">Failed to resolve entry program</p>
          <p className="text-xs text-cx-muted">
            {entryProgramErr instanceof Error ? entryProgramErr.message : "Unknown error"}
          </p>
        </div>
      );
    } else {
      centerContent = (
        <EmptyState
          title="No entry program in estate"
          description="Pick a program from Program Explorer or open a COBOL file in the Editor."
          actions={
            <Button variant="secondary" size="sm" onClick={() => setActiveWorkspace("program")}>
              Open Program Explorer
            </Button>
          }
        />
      );
    }
  } else if (isLoading) {
    centerContent = (
      <div className="flex h-full flex-col items-center justify-center gap-3 text-cx-muted">
        <Loader2 className="animate-spin text-cx-muted" size={32} />
        <p className="text-sm">
          Loading dependency graph for <span className="font-mono text-cx-text">{centerName}</span>…
        </p>
      </div>
    );
  } else if (isError) {
    centerContent = (
      <div className="flex h-full flex-col items-center justify-center gap-2 px-8 text-center">
        <p className="text-sm text-cx-danger">Failed to load graph</p>
        <p className="text-xs text-cx-muted">{error instanceof Error ? error.message : "Unknown error"}</p>
      </div>
    );
  } else if (data?.error || !data?.center) {
    centerContent = (
      <div className="flex h-full flex-col items-center justify-center gap-3 px-8 text-center">
        <p className="text-sm text-cx-warning">Program &quot;{centerName}&quot; not found in estate</p>
        <p className="text-xs text-cx-muted">Open a COBOL file in the Editor, or pick a program from Program Explorer.</p>
      </div>
    );
  } else {
    centerContent = (
      <GraphCanvasView
        ref={graphRef}
        data={data}
        depth={depth}
        onDepthChange={handleDepthChange}
        onSelect={handleGraphSelect}
        onRecenter={handleGraphRecenter}
        onOpenNode={handleOpenNode}
        selectedEntity={selectedEntity}
        onCloseInspector={clearSelection}
        onOpenSource={handleOpenSource}
        onInspectorRecenter={(kind, name, id) => {
          setGraphCenter({ kind, name, id });
          setSelectedEntity({ kind, name, id });
        }}
      />
    );
  }

  const centerNodeId = data?.center?.id;
  const crossEdges = (data?.edges ?? []).filter((e) => e.from === centerNodeId || e.to === centerNodeId);
  const callStack = crossEdges.filter((e) => e.rel_type === "CALLS" || e.label.toLowerCase().includes("call"));
  const historyNodes = (data?.nodes ?? []).filter((n) => n.modified).sort((a, b) => String(b.modified).localeCompare(String(a.modified)));

  const bottom = (
    <BottomPanelTabs
      tabs={[
        { id: "references", label: "References" },
        { id: "cross", label: "Cross References" },
        { id: "callstack", label: "Call Stack" },
        { id: "history", label: "History" },
      ]}
      active={bottomTab}
      onChange={setBottomTab}
    >
      {bottomTab === "references" && (
        <ul className="space-y-0.5 font-mono text-xs">
          {(data?.nodes ?? []).slice(0, 30).map((n) => (
            <li key={n.id} className={cn("rounded-md px-2 py-1.5 transition-colors hover:bg-overlay-subtle", n.is_center && "text-cx-text bg-overlay-hover")}>
              {n.kind}: {n.name}
            </li>
          ))}
        </ul>
      )}
      {bottomTab === "cross" && (
        <ul className="space-y-0.5 font-mono text-xs">
          {crossEdges.map((e, i) => (
            <li key={i} className="rounded-md px-2 py-1.5 hover:bg-overlay-subtle">
              {e.label}: {e.from} → {e.to}
            </li>
          ))}
          {!crossEdges.length && <li className="text-cx-muted">No cross references for center node.</li>}
        </ul>
      )}
      {bottomTab === "callstack" && (
        <ul className="space-y-0.5 font-mono text-xs">
          {callStack.map((e, i) => (
            <li key={i} className="rounded-md px-2 py-1.5 hover:bg-overlay-subtle">
              {e.from} → {e.to} ({e.rel_type})
            </li>
          ))}
          {!callStack.length && <li className="text-cx-muted">No call relationships in current subgraph.</li>}
        </ul>
      )}
      {bottomTab === "history" && (
        <ul className="space-y-0.5 font-mono text-xs">
          {historyNodes.map((n) => (
            <li key={n.id} className="rounded-md px-2 py-1.5 hover:bg-overlay-subtle">
              {n.name} · {String(n.modified).slice(0, 10)}
            </li>
          ))}
          {!historyNodes.length && <li className="text-cx-muted">No modification dates available.</li>}
        </ul>
      )}
      {selectedEntity && (
        <div className="mt-4 border-t border-overlay pt-4">
          <AICard title={`${selectedEntity.name} context`} confidence={82}>
            Selected {selectedEntity.kind} · explore inbound and outbound edges in the graph inspector.
          </AICard>
        </div>
      )}
    </BottomPanelTabs>
  );

  const toolbar = centerName ? (
    <div className="flex items-center justify-between gap-4">
      <div>
        <h1 className="font-mono text-sm font-semibold text-cx-text">{centerName}</h1>
        <p className="text-[10px] uppercase tracking-wider text-cx-muted">Dependency Graph · depth {depth}</p>
      </div>
      <div className="flex items-center gap-2">
        {data?.center?.health && <StatusBadge status={data.center.health} label={data.center.health} />}
        <StatusBadge status="healthy" label={`${data?.nodes?.length ?? 0} nodes`} animated={false} />
      </div>
    </div>
  ) : undefined;

  if (fullscreen) {
    return <div className="fixed inset-0 z-[100] bg-[#080a0e]">{centerContent}</div>;
  }

  return (
    <ShellPanels
      left={left}
      leftOpen={leftOpen}
      center={
        <div className="relative h-full">
          {!leftOpen && (
            <button
              type="button"
              onClick={() => setLeftOpen(true)}
              className="absolute left-0 top-1/2 z-10 flex h-10 w-6 -translate-y-1/2 items-center justify-center rounded-r-md border border-l-0 border-overlay-strong bg-surface-panel/90 text-cx-muted shadow-elevation-2 backdrop-blur-md hover:bg-surface-raised hover:text-cx-text"
              title="Show sources"
            >
              <ChevronRight size={14} />
            </button>
          )}
          {centerContent}
          {data?.center && (
            <button
              type="button"
              onClick={() => setBottomOpen((v) => !v)}
              className="absolute bottom-3 left-3 z-10 rounded-lg border border-overlay-strong bg-surface-card/90 px-2 py-1 text-[10px] text-cx-muted backdrop-blur-md hover:text-cx-text"
            >
              {bottomOpen ? "Hide references" : "Show references"}
            </button>
          )}
        </div>
      }
      bottom={bottomOpen ? bottom : undefined}
      toolbar={toolbar}
      background="graph"
      bottomOpen={bottomOpen}
      rightOpen={false}
    />
  );
}
