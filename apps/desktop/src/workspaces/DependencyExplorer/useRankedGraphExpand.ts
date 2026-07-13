import { useCallback, useEffect, useRef, useState } from "react";

import { api, type SubgraphResponse } from "@/api/client";
import type { GraphPayload } from "@/design-system/graph";
import { DEFAULT_EXPAND_BUDGET } from "@/design-system/graph/constants/edgeProjection";
import { GUIDE_VIEW_KINDS } from "@/design-system/graph/constants/guideViewKinds";
import { GraphExpandEngine } from "@/design-system/graph/engine/GraphExpandEngine";
import { subgraphToPayload } from "@/design-system/graph/utils/graphTransform";
import type { GraphViewMode } from "@/stores/graphStore";

interface UseRankedGraphExpandArgs {
  projectId: string;
  centerKind: string;
  centerName: string;
  viewMode: GraphViewMode;
  enabled: boolean;
  pinnedNodeIds: Set<string>;
  onFitView?: () => void;
}

export function useRankedGraphExpand({
  projectId,
  centerKind,
  centerName,
  viewMode,
  enabled,
  pinnedNodeIds,
  onFitView,
}: UseRankedGraphExpandArgs) {
  const engineRef = useRef(new GraphExpandEngine());
  const expansionChildrenRef = useRef<Map<string, Set<string>>>(new Map());
  const [graphPayload, setGraphPayload] = useState<GraphPayload | undefined>();
  const [rankedMeta, setRankedMeta] = useState<SubgraphResponse | undefined>();
  const [loading, setLoading] = useState(false);
  const [expandedNodeIds, setExpandedNodeIds] = useState<Set<string>>(() => new Set());

  const fetchRanked = useCallback(
    async (opts: {
      expandMode: "seed" | "expand" | "global";
      visible?: string[];
      expandFrom?: string;
    }) => {
      return api.dependencySubgraph(projectId, centerKind, centerName, 1, {
        expandMode: opts.expandMode,
        visible: opts.visible,
        budget: DEFAULT_EXPAND_BUDGET,
        projection: viewMode,
        kindFilter: viewMode === "guide" ? [...GUIDE_VIEW_KINDS] : undefined,
        pinned: [...pinnedNodeIds],
        expandFrom: opts.expandFrom,
      });
    },
    [projectId, centerKind, centerName, viewMode, pinnedNodeIds],
  );

  const loadSeed = useCallback(async () => {
    if (!enabled || !centerName) return;
    setLoading(true);
    try {
      const chunk = await fetchRanked({ expandMode: "seed" });
      if (chunk.error || !chunk.center) {
        setGraphPayload(undefined);
        setRankedMeta(undefined);
        return;
      }
      engineRef.current.resetCache();
      engineRef.current.applySeed(
        chunk.center.id,
        centerKind,
        centerName,
        subgraphToPayload(chunk),
        viewMode,
      );
      engineRef.current.pinnedVisible(pinnedNodeIds);
      expansionChildrenRef.current.clear();
      setExpandedNodeIds(new Set());
      setRankedMeta(chunk);
      setGraphPayload({ ...engineRef.current.projectPayload() });
      onFitView?.();
    } finally {
      setLoading(false);
    }
  }, [enabled, centerName, centerKind, fetchRanked, viewMode, pinnedNodeIds, onFitView]);

  useEffect(() => {
    if (!enabled) {
      engineRef.current.resetCache();
      setGraphPayload(undefined);
      setRankedMeta(undefined);
      return;
    }
    void loadSeed();
  }, [enabled, centerKind, centerName, viewMode, loadSeed]);

  const expandNode = useCallback(
    async (nodeId: string, _kind: string, name: string) => {
      const before = new Set(engineRef.current.visibleIds());
      const chunk = await fetchRanked({
        expandMode: "expand",
        expandFrom: nodeId,
        visible: engineRef.current.visibleIds(),
      });
      if (chunk.error || !chunk.center) {
        return { ok: false as const, name };
      }
      const addedIds = chunk.nodes.map((n) => n.id).filter((id) => !before.has(id));
      if (!addedIds.length) {
        return { ok: false as const, name, empty: true as const };
      }
      engineRef.current.applyExpand(subgraphToPayload(chunk), addedIds);
      engineRef.current.pinnedVisible(pinnedNodeIds);
      expansionChildrenRef.current.set(nodeId, new Set(addedIds));
      setExpandedNodeIds((prev) => new Set([...prev, nodeId]));
      setRankedMeta(chunk);
      setGraphPayload({ ...engineRef.current.projectPayload() });
      onFitView?.();
      return { ok: true as const, name, count: addedIds.length };
    },
    [fetchRanked, pinnedNodeIds, onFitView],
  );

  const globalExpand = useCallback(async () => {
    const before = new Set(engineRef.current.visibleIds());
    const chunk = await fetchRanked({
      expandMode: "global",
      visible: engineRef.current.visibleIds(),
    });
    if (chunk.error || !chunk.center) return { added: 0 };
    const addedIds = chunk.nodes.map((n) => n.id).filter((id) => !before.has(id));
    if (!addedIds.length) return { added: 0 };
    engineRef.current.applyExpand(subgraphToPayload(chunk), addedIds);
    engineRef.current.pinnedVisible(pinnedNodeIds);
    setRankedMeta(chunk);
    setGraphPayload({ ...engineRef.current.projectPayload() });
    onFitView?.();
    return { added: addedIds.length };
  }, [fetchRanked, pinnedNodeIds, onFitView]);

  const collapseToFocus = useCallback(async () => {
    await loadSeed();
  }, [loadSeed]);

  const collapseNode = useCallback(
    (nodeId: string) => {
      const toRemove = expansionChildrenRef.current.get(nodeId);
      if (!toRemove?.size) return;
      engineRef.current.removeVisible(toRemove);
      expansionChildrenRef.current.delete(nodeId);
      setExpandedNodeIds((prev) => {
        const next = new Set(prev);
        next.delete(nodeId);
        return next;
      });
      setGraphPayload({ ...engineRef.current.projectPayload() });
      onFitView?.();
    },
    [onFitView],
  );

  return {
    graphPayload,
    rankedMeta,
    rankedLoading: loading,
    expandedNodeIds,
    expandNode,
    globalExpand,
    collapseToFocus,
    collapseNode,
  };
}
