import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { useQuery } from "@tanstack/react-query";
import { ChevronLeft, ChevronRight, Loader2, Box, Replace } from "lucide-react";

import { api } from "@/api/client";
import { ChangeProgramDialog } from "@/components/ChangeProgramDialog";
import { ShellPanels } from "@/design-system/ShellPanels";
import { PanelSection } from "@/design-system/WorkspaceBackground";
import { StatusChip } from "@/design-system/StatusChip";
import { EmptyState } from "@/design-system/EmptyState";
import { AICard } from "@/design-system/AICard";
import { Button } from "@/design-system/Button";
import { ProgramBriefPanel } from "@/design-system/ProgramBriefPanel";
import {
  GraphCanvasView,
  depthPresetToApi,
  type GraphCanvasHandle,
  type DepthPreset,
  type GraphPayload,
} from "@/design-system/graph";
import { progressiveGraphLoader } from "@/design-system/graph/engine/ProgressiveGraphLoader";
import { subgraphToPayload } from "@/design-system/graph/utils/graphTransform";
import { resolveGraphPayloadSync } from "./graphPayloadSync";
import { useRankedGraphExpand } from "./useRankedGraphExpand";
import { GUIDE_VIEW_KINDS, GUIDE_VIEW_MAX_NODES, groupKindLabel } from "@/design-system/graph/constants/guideViewKinds";
import { BottomPanelTabs } from "@/shell/BottomPanel";
import { useWorkspaceStore } from "@/stores/workspaceStore";
import { useGraphStore } from "@/stores/graphStore";
import { useSettingsStore, type DependencyCenterTab } from "@/stores/settingsStore";
import { openEntityInEditor } from "@/lib/workspaceActions";
import { showToast } from "@/lib/toast";
import { cn } from "@/lib/utils";

function validGraphCenter(center: { kind?: string; name?: string; id?: string } | null) {
  if (!center?.name?.trim()) return null;
  return center;
}

export function DependencyExplorerWorkspace() {
  // #region agent log
  fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix',hypothesisId:'A',location:'DependencyExplorer/index.tsx:render',message:'DependencyExplorer render',data:{t:Date.now()},timestamp:Date.now()})}).catch(()=>{});
  // #endregion
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const graphCenter = useWorkspaceStore((s) => s.graphCenter);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const selectedEntity = useWorkspaceStore((s) => s.selectedEntity);
  const setSelectedEntity = useWorkspaceStore((s) => s.setSelectedEntity);
  const estateBuilding = useWorkspaceStore((s) => s.estateBuilding);
  const estateReady = useWorkspaceStore((s) => s.estateReady);
  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);
  const openFile = useWorkspaceStore((s) => s.openFile);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const clearSelection = useGraphStore((s) => s.clearSelection);
  const fullscreen = useGraphStore((s) => s.fullscreen);
  const depthPreset = useGraphStore((s) => s.depthPreset);
  const setDepthPreset = useGraphStore((s) => s.setDepthPreset);
  const viewMode = useGraphStore((s) => s.viewMode);
  const setViewMode = useGraphStore((s) => s.setViewMode);
  const setLayoutKind = useGraphStore((s) => s.setLayoutKind);
  const pinnedNodeIds = useGraphStore((s) => s.pinnedNodeIds);
  const centerTab = useSettingsStore((s) => s.dependencyCenterTab);
  const setCenterTab = useSettingsStore((s) => s.setDependencyCenterTab);

  const [leftOpen, setLeftOpen] = useState(true);
  const [bottomOpen, setBottomOpen] = useState(false);
  const [changeProgramOpen, setChangeProgramOpen] = useState(false);
  const [mapMounted, setMapMounted] = useState(centerTab === "map");
  const [graphPayload, setGraphPayload] = useState<GraphPayload | undefined>();
  const [expandedNodeIds, setExpandedNodeIds] = useState<Set<string>>(() => new Set());
  const expansionChildrenRef = useRef<Map<string, Set<string>>>(new Map());
  const graphRef = useRef<GraphCanvasHandle>(null);
  const depth = depthPreset;
  const pendingFitRef = useRef(false);
  const lastPayloadKeyRef = useRef<string | null>(null);

  const fitGraphView = useCallback(() => {
    requestAnimationFrame(() => graphRef.current?.fitView());
  }, []);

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
    // #region agent log
    fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix',hypothesisId:'B',location:'DependencyExplorer/index.tsx:entryProgramEffect',message:'entry-program effect',data:{hasValidCenter:!!validCenter,found:entryProgram?.found,programName:entryProgram?.program?.name??null},timestamp:Date.now()})}).catch(()=>{});
    // #endregion
    if (validCenter || !entryProgram?.found || !entryProgram.program) return;
    const p = entryProgram.program;
    setGraphCenter({ kind: p.kind, name: p.name, id: p.id });
    setSelectedEntity({ kind: p.kind, name: p.name, id: p.id });
  }, [entryProgram, validCenter, setGraphCenter, setSelectedEntity]);

  useEffect(() => {
    // #region agent log
    fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix',hypothesisId:'B',location:'DependencyExplorer/index.tsx:invalidCenterEffect',message:'invalid-center effect',data:{hasGraphCenter:!!graphCenter,graphCenterName:graphCenter?.name??null,hasValidCenter:!!validCenter,willClear:!!(graphCenter&&!validCenter)},timestamp:Date.now()})}).catch(()=>{});
    // #endregion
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

  const { data: estateStatus } = useQuery({
    queryKey: ["estate-status", projectId],
    queryFn: () => api.estateStatus(projectId),
    enabled: !!projectId,
    refetchInterval: estateBuilding ? 2000 : 10000,
  });

  const hasEstateData =
    estateReady ||
    (estateStatus?.built ?? false) ||
    (estateStatus?.entity_count ?? 0) > 0;
  const initialBuild = estateBuilding && !hasEstateData;

  const centerKind = validCenter?.kind ?? "program";
  const centerName = validCenter?.name ?? "";
  const useRankedExpand = viewMode === "guide" || depth === 1;
  const apiDepth = depthPresetToApi(depth);
  const canQuery = !!projectId && !!centerName && (!estateBuilding || hasEstateData);

  const ranked = useRankedGraphExpand({
    projectId,
    centerKind,
    centerName,
    viewMode,
    enabled: canQuery && useRankedExpand,
    pinnedNodeIds,
    onFitView: fitGraphView,
  });

  useEffect(() => {
    if (centerTab === "map") {
      setMapMounted(true);
    }
  }, [centerTab]);

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ["subgraph", projectId, centerKind, centerName, apiDepth, viewMode],
    queryFn: () =>
      api.dependencySubgraph(projectId, centerKind, centerName, apiDepth, {
        kindFilter: viewMode === "guide" ? [...GUIDE_VIEW_KINDS] : undefined,
        maxNodes:
          viewMode === "guide"
            ? GUIDE_VIEW_MAX_NODES
            : apiDepth === 0
              ? 500
              : undefined,
      }),
    enabled: canQuery && !useRankedExpand,
  });

  const subgraphMeta = useRankedExpand ? ranked.rankedMeta : data;
  const graphLoading = useRankedExpand ? ranked.rankedLoading : isLoading;
  const displayPayload = useRankedExpand ? ranked.graphPayload : graphPayload;
  const displayExpandedIds = useRankedExpand ? ranked.expandedNodeIds : expandedNodeIds;

  useEffect(() => {
    if (useRankedExpand) return;
    const sync = resolveGraphPayloadSync(
      centerKind,
      centerName,
      apiDepth,
      viewMode,
      data,
      lastPayloadKeyRef.current,
    );

    // #region agent log
    fetch('http://127.0.0.1:7718/ingest/cc43555e-a824-456f-a063-fc02faae2d92',{method:'POST',headers:{'Content-Type':'application/json','X-Debug-Session-Id':'2ded22'},body:JSON.stringify({sessionId:'2ded22',runId:'pre-fix',hypothesisId:'A',location:'DependencyExplorer/index.tsx:syncEffect',message:'graph payload sync',data:{action:sync.action,key:sync.action==='set'?sync.key:null,lastKey:lastPayloadKeyRef.current,centerKind,centerName,apiDepth,viewMode,hasDataCenter:!!data?.center,nodeCount:data?.nodes?.length??0},timestamp:Date.now()})}).catch(()=>{});
    // #endregion

    if (sync.action === "clear") {
      expansionChildrenRef.current.clear();
      lastPayloadKeyRef.current = null;
      setGraphPayload((prev) => (prev === undefined ? prev : undefined));
      setExpandedNodeIds((prev) => (prev.size === 0 ? prev : new Set()));
      return;
    }

    if (sync.action === "noop") {
      return;
    }

    lastPayloadKeyRef.current = sync.key;
    progressiveGraphLoader.reset(sync.payload);
    expansionChildrenRef.current.clear();
    setExpandedNodeIds((prev) => (prev.size === 0 ? prev : new Set()));
    setGraphPayload(sync.payload);
  }, [data, centerKind, centerName, apiDepth, viewMode, useRankedExpand]);

  const handleExpandNode = useCallback(
    async (nodeId: string, kind: string, name: string) => {
      if (!projectId) return;
      if (useRankedExpand) {
        try {
          const result = await ranked.expandNode(nodeId, kind, name);
          if (!result.ok) {
            showToast(
              "empty" in result && result.empty
                ? `No new connections for ${name}`
                : `Could not expand ${name}`,
              "empty" in result && result.empty ? "info" : "warning",
            );
            return;
          }
          showToast(
            `Expanded ${name} (+${result.count} node${result.count === 1 ? "" : "s"})`,
            "success",
          );
        } catch (err) {
          showToast(err instanceof Error ? err.message : "Expand failed", "error");
        }
        return;
      }
      try {
        const chunk = await api.dependencySubgraph(projectId, kind, name, 1, {
          kindFilter: viewMode === "guide" ? [...GUIDE_VIEW_KINDS] : undefined,
          maxNodes: viewMode === "guide" ? GUIDE_VIEW_MAX_NODES : undefined,
        });
        if (chunk.error || !chunk.center) {
          showToast(`Could not expand ${name}`, "warning");
          return;
        }
        const beforeIds = new Set(progressiveGraphLoader.getPayload().nodes.map((n) => n.id));
        const merged = progressiveGraphLoader.mergeChunk(subgraphToPayload(chunk));
        const addedIds = merged.nodes.filter((n) => !beforeIds.has(n.id)).map((n) => n.id);
        if (!addedIds.length) {
          showToast(`No new connections for ${name}`, "info");
          return;
        }
        expansionChildrenRef.current.set(nodeId, new Set(addedIds));
        setExpandedNodeIds((prev) => new Set([...prev, nodeId]));
        setGraphPayload({ ...merged });
        fitGraphView();
        showToast(`Expanded ${name} (+${addedIds.length} node${addedIds.length === 1 ? "" : "s"})`, "success");
      } catch (err) {
        showToast(err instanceof Error ? err.message : "Expand failed", "error");
      }
    },
    [projectId, viewMode, useRankedExpand, ranked, fitGraphView],
  );

  const handleCollapseNode = useCallback(
    (nodeId: string) => {
      if (useRankedExpand) {
        ranked.collapseNode(nodeId);
        return;
      }
    const toRemove = expansionChildrenRef.current.get(nodeId);
    if (!toRemove?.size) return;
    const removeSet = new Set(toRemove);
    const current = progressiveGraphLoader.getPayload();
    const pruned: GraphPayload = {
      ...current,
      nodes: current.nodes.filter((n) => !removeSet.has(n.id)),
      edges: current.edges.filter((e) => !removeSet.has(e.from) && !removeSet.has(e.to)),
    };
    progressiveGraphLoader.reset(pruned);
    expansionChildrenRef.current.delete(nodeId);
    setExpandedNodeIds((prev) => {
      const next = new Set(prev);
      next.delete(nodeId);
      return next;
    });
    setGraphPayload({ ...pruned });
    fitGraphView();
  },
    [useRankedExpand, ranked, fitGraphView],
  );

  const handleGlobalExpand = useCallback(async () => {
    if (!useRankedExpand) return;
    try {
      const { added } = await ranked.globalExpand();
      if (!added) {
        showToast("No new connections to reveal", "info");
        return;
      }
      showToast(`Expanded wave (+${added} node${added === 1 ? "" : "s"})`, "success");
    } catch (err) {
      showToast(err instanceof Error ? err.message : "Expand failed", "error");
    }
  }, [useRankedExpand, ranked]);

  const handleCollapseToFocus = useCallback(async () => {
    if (!useRankedExpand) return;
    try {
      await ranked.collapseToFocus();
      showToast("Collapsed to focus neighborhood", "success");
    } catch (err) {
      showToast(err instanceof Error ? err.message : "Collapse failed", "error");
    }
  }, [useRankedExpand, ranked]);

  useEffect(() => {
    if (!pendingFitRef.current || centerTab !== "map" || !subgraphMeta?.center) return;
    pendingFitRef.current = false;
    requestAnimationFrame(() => graphRef.current?.fitView());
  }, [centerTab, subgraphMeta?.center]);

  function handleOpenMap() {
    setViewMode("guide");
    setLayoutKind("vertical");
    setDepthPreset(1);
    setMapMounted(true);
    setCenterTab("map");
    pendingFitRef.current = true;
  }

  function handleCenterTabChange(tab: DependencyCenterTab) {
    if (tab === "map") setMapMounted(true);
    setCenterTab(tab);
  }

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

  function handleChangeProgram(item: { kind: string; name: string }) {
    setGraphCenter({ kind: item.kind, name: item.name });
    setSelectedEntity({ kind: item.kind, name: item.name });
    clearSelection();
    pendingFitRef.current = true;
    showToast(`Graph centered on ${item.name}`, "success");
  }

  const left = (
    <div className="flex h-full flex-col overflow-hidden">
      <div className="flex items-center justify-between border-b border-overlay px-4 py-3">
        <h2 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Sources</h2>
        <button type="button" onClick={() => setLeftOpen(false)} className="text-cx-muted hover:text-cx-text">
          <ChevronLeft size={14} />
        </button>
      </div>
      {centerTab === "brief" && centerName && (
        <p className="border-b border-overlay px-4 py-2 text-[10px] leading-snug text-cx-muted">
          Lists show everything; the map hides detail in Guide view.
        </p>
      )}
      <div className="flex-1 overflow-auto">
        <PanelSection title="Current Program">
          <div className="rounded-xl border border-overlay-strong bg-overlay-muted px-3 py-2.5">
            <div className="flex items-center gap-2">
              <Box size={14} className="text-cx-text" />
              <span className="font-mono text-sm font-medium">
                {centerName || (entryProgramLoading ? "Resolving…" : "No program selected")}
              </span>
            </div>
            {subgraphMeta?.center?.health && (
              <div className="mt-1.5">
                <StatusChip status={subgraphMeta.center.health} label={subgraphMeta.center.health} />
              </div>
            )}
          </div>
          <Button
            variant="secondary"
            size="sm"
            className="mt-2 w-full justify-center gap-1.5"
            onClick={() => setChangeProgramOpen(true)}
          >
            <Replace size={14} />
            Change program
          </Button>
        </PanelSection>
        {(subgraphMeta?.groups ?? []).map((g) => {
          const hidden = g.hidden_count ?? 0;
          const title =
            hidden > 0
              ? `${groupKindLabel(g.kind)} (${g.count}${hidden > 0 ? `, ${hidden} in Expert view` : ""})`
              : `${groupKindLabel(g.kind)} (${g.count})`;
          return (
          <PanelSection key={g.kind} title={title}>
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
              {hidden > 0 && (
                <li className="px-2 py-1 text-[10px] text-cx-muted">
                  +{hidden} more in Expert view
                </li>
              )}
            </ul>
          </PanelSection>
          );
        })}
      </div>
    </div>
  );

  let centerContent: React.ReactNode;

  if (initialBuild) {
    centerContent = (
      <div className="flex h-full flex-col items-center justify-center gap-3 px-8 text-center text-cx-muted">
        <Loader2 className="animate-spin text-cx-muted" size={32} />
        <p className="text-sm">
          Indexing estate… {estateStatus?.progress_pct != null ? `${estateStatus.progress_pct}%` : ""}
        </p>
        {estateStatus?.current_file && (
          <p className="max-w-lg truncate font-mono text-xs text-cx-muted/80">{estateStatus.current_file}</p>
        )}
        {estateStatus?.build_error && (
          <p className="text-xs text-cx-danger">{estateStatus.build_error}</p>
        )}
        <p className="text-xs">Graph will appear once enough programs are indexed.</p>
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
  } else if (graphLoading) {
    centerContent = (
      <div className="flex h-full flex-col items-center justify-center gap-3 text-cx-muted">
        <Loader2 className="animate-spin text-cx-muted" size={32} />
        <p className="text-sm">
          Loading {centerTab === "brief" ? "program summary" : "dependency graph"} for{" "}
          <span className="font-mono text-cx-text">{centerName}</span>…
        </p>
      </div>
    );
  } else if (!useRankedExpand && isError) {
    centerContent = (
      <div className="flex h-full flex-col items-center justify-center gap-2 px-8 text-center">
        <p className="text-sm text-cx-danger">Failed to load graph</p>
        <p className="text-xs text-cx-muted">{error instanceof Error ? error.message : "Unknown error"}</p>
      </div>
    );
  } else if (subgraphMeta?.error || !subgraphMeta?.center) {
    centerContent = (
      <div className="flex h-full flex-col items-center justify-center gap-3 px-8 text-center">
        <p className="text-sm text-cx-warning">Program &quot;{centerName}&quot; not found in estate</p>
        <p className="text-xs text-cx-muted">Open a COBOL file in the Editor, or pick a program from Program Explorer.</p>
      </div>
    );
  } else {
    centerContent = (
      <div className="flex h-full min-h-0 flex-col">
        <div className="shrink-0 border-b border-overlay px-4 py-3">
          <div className="flex items-center justify-between gap-3">
            <div className="flex w-fit gap-1 rounded-lg border border-overlay-strong bg-overlay-subtle p-0.5">
              <button
                type="button"
                onClick={() => handleCenterTabChange("brief")}
                className={cn(
                  "rounded-md px-3 py-1.5 text-xs font-semibold transition-colors",
                  centerTab === "brief"
                    ? "bg-interactive-muted text-interactive ring-1 ring-interactive/30"
                    : "text-cx-muted hover:text-cx-text",
                )}
              >
                Brief
              </button>
              <button
                type="button"
                onClick={() => handleCenterTabChange("map")}
                className={cn(
                  "rounded-md px-3 py-1.5 text-xs font-semibold transition-colors",
                  centerTab === "map"
                    ? "bg-overlay-muted text-cx-text ring-1 ring-overlay-strong"
                    : "text-cx-muted hover:text-cx-text",
                )}
              >
                Map
              </button>
            </div>
            <button
              type="button"
              onClick={() => setBottomOpen((v) => !v)}
              className="shrink-0 rounded-lg border border-overlay-strong bg-surface-card/90 px-2.5 py-1.5 text-[10px] text-cx-muted hover:text-cx-text"
            >
              {bottomOpen ? "Hide references" : "Show references"}
            </button>
          </div>
          <p className="mt-1.5 text-[10px] text-cx-muted">
            {centerTab === "brief" ? "Summary and connections" : "Visual dependency map"}
          </p>
        </div>
        <div className="flex min-h-0 flex-1 flex-col overflow-hidden">
          {centerTab === "brief" ? (
            <ProgramBriefPanel
              projectId={projectId}
              kind={centerKind}
              name={centerName}
              subgraphGroups={subgraphMeta?.groups}
              className="min-h-0 flex-1"
              onSelectEntity={(item) => {
                setGraphCenter({ kind: item.kind, name: item.name, id: item.id });
                setSelectedEntity({ kind: item.kind, name: item.name, id: item.id });
              }}
              onOpenMap={handleOpenMap}
              onOpenSource={handleOpenSource}
              onShowReferences={() => {
                setBottomOpen(true);
                setBottomTab("references");
              }}
            />
          ) : mapMounted ? (
            <div className="min-h-0 flex-1">
            <GraphCanvasView
              ref={graphRef}
              data={displayPayload ?? subgraphMeta}
              depth={depth}
              onDepthChange={handleDepthChange}
              onSelect={handleGraphSelect}
              onRecenter={handleGraphRecenter}
              onOpenNode={handleOpenNode}
              onExpandNode={handleExpandNode}
              onCollapseNode={handleCollapseNode}
              expandedNodeIds={displayExpandedIds}
              rankedControls={useRankedExpand}
              onGlobalExpand={handleGlobalExpand}
              onCollapseToFocus={handleCollapseToFocus}
              selectedEntity={selectedEntity}
              onCloseInspector={clearSelection}
              onOpenSource={handleOpenSource}
              onInspectorRecenter={(kind, name, id) => {
                setGraphCenter({ kind, name, id });
                setSelectedEntity({ kind, name, id });
              }}
            />
            </div>
          ) : null}
        </div>
      </div>
    );
  }

  const centerNodeId = subgraphMeta?.center?.id;
  const nodeNameById = new Map((subgraphMeta?.nodes ?? displayPayload?.nodes ?? []).map((n) => [n.id, n.name]));
  const crossEdges = (subgraphMeta?.edges ?? displayPayload?.edges ?? []).filter(
    (e) => e.from === centerNodeId || e.to === centerNodeId,
  );
  const callStack = crossEdges.filter((e) => e.rel_type === "CALLS" || e.label.toLowerCase().includes("call"));
  const historyNodes = (subgraphMeta?.nodes ?? displayPayload?.nodes ?? [])
    .filter((n) => n.modified)
    .sort((a, b) => String(b.modified).localeCompare(String(a.modified)));
  const displayEdges = displayPayload?.edges ?? subgraphMeta?.edges ?? [];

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
          {(displayEdges).slice(0, 40).map((e, i) => (
            <li key={i} className="rounded-md px-2 py-1.5 transition-colors hover:bg-overlay-subtle">
              {e.label || e.rel_type}: {nodeNameById.get(e.from) ?? e.from} → {nodeNameById.get(e.to) ?? e.to}
            </li>
          ))}
          {!displayEdges.length && <li className="text-cx-muted">No edges in current subgraph.</li>}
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
        <p className="text-[10px] uppercase tracking-wider text-cx-muted">
          {centerTab === "brief" ? "Program Brief" : `Dependency Map · depth ${viewMode === "guide" ? 1 : depth}`}
        </p>
      </div>
      <div className="flex items-center gap-2">
        {subgraphMeta?.center?.health && (
          <StatusChip status={subgraphMeta.center.health} label={subgraphMeta.center.health} />
        )}
        <StatusChip
          status="healthy"
          label={`${displayPayload?.nodes?.length ?? subgraphMeta?.nodes?.length ?? 0} nodes`}
        />
      </div>
    </div>
  ) : undefined;

  if (fullscreen) {
    return (
      <>
        <div className="fixed inset-0 z-[100] bg-surface-workspace">{centerContent}</div>
        <ChangeProgramDialog
          open={changeProgramOpen}
          onClose={() => setChangeProgramOpen(false)}
          projectId={projectId}
          currentName={centerName}
          currentKind={centerKind}
          onSelect={handleChangeProgram}
        />
      </>
    );
  }

  return (
    <>
      <ShellPanels
        left={left}
        leftOpen={leftOpen}
        center={
          <div className="relative flex h-full flex-col">
            {estateBuilding && hasEstateData && (
              <div className="shrink-0 border-b border-interactive/20 bg-interactive-muted px-4 py-2 text-xs text-interactive">
                Re-indexing estate ({estateStatus?.progress_pct ?? "…"}%) — graph may update as indexing continues.
              </div>
            )}
            <div className="relative min-h-0 flex-1">
              {centerContent}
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
            </div>
          </div>
        }
        bottom={bottomOpen ? bottom : undefined}
        toolbar={toolbar}
        background="graph"
        bottomOpen={bottomOpen}
        rightOpen={false}
      />
      <ChangeProgramDialog
        open={changeProgramOpen}
        onClose={() => setChangeProgramOpen(false)}
        projectId={projectId}
        currentName={centerName}
        currentKind={centerKind}
        onSelect={handleChangeProgram}
      />
    </>
  );
}
