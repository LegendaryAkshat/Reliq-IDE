import { useEffect, useRef } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/api/client";
import { useWorkspaceStore } from "@/stores/workspaceStore";

/** Poll estate build status and invalidate queries when build completes. */
export function useEstateBuildPoll(projectId: string | null) {
  const setEstateBuilding = useWorkspaceStore((s) => s.setEstateBuilding);
  const setEstateReady = useWorkspaceStore((s) => s.setEstateReady);
  const qc = useQueryClient();
  const wasBuilding = useRef(false);

  const { data } = useQuery({
    queryKey: ["estate-status", projectId],
    queryFn: () => api.estateStatus(projectId!),
    enabled: !!projectId,
    refetchInterval: (query) => (query.state.data?.building ? 2000 : 10000),
  });

  useEffect(() => {
    if (!data) return;
    setEstateBuilding(data.building);
    setEstateReady(data.built && !data.building);
  }, [data, setEstateBuilding, setEstateReady]);

  const prevEntityCount = useRef(0);
  useEffect(() => {
    if (!projectId || !data) return;
    if (data.building && data.entity_count > prevEntityCount.current) {
      qc.invalidateQueries({ queryKey: ["subgraph", projectId] });
      qc.invalidateQueries({ queryKey: ["entry-program", projectId] });
    }
    prevEntityCount.current = data.entity_count;
  }, [data, projectId, qc]);

  useEffect(() => {
    if (!projectId || !data) return;
    if (wasBuilding.current && !data.building && data.built) {
      qc.invalidateQueries({ queryKey: ["subgraph", projectId] });
      qc.invalidateQueries({ queryKey: ["program-intel", projectId] });
      qc.invalidateQueries({ queryKey: ["entry-program", projectId] });
      qc.invalidateQueries({ queryKey: ["dashboard", projectId] });
      qc.invalidateQueries({ queryKey: ["jobs", projectId] });
      qc.invalidateQueries({ queryKey: ["tree", projectId] });
      qc.invalidateQueries({ queryKey: ["workspace", projectId] });
      qc.removeQueries({ queryKey: ["search-business", projectId] });
      qc.invalidateQueries({ queryKey: ["knowledge-inventory", projectId] });
      void api.ragEnsure(projectId).catch(() => {});
    }
    wasBuilding.current = data.building;
  }, [data, projectId, qc]);

  return data;
}
