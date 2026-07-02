import { useEffect, useRef } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";

import { api } from "@/api/client";

/** Ensure per-project lexical/semantic RAG index when graph is ready. */
export function useProjectRagEnsure(projectId: string | null) {
  const qc = useQueryClient();
  const requestedLexical = useRef<string | null>(null);
  const requestedSemantic = useRef<string | null>(null);

  const { data: ragStatus } = useQuery({
    queryKey: ["rag-status", projectId],
    queryFn: () => api.ragStatus(projectId!),
    enabled: !!projectId,
    refetchInterval: (query) => (query.state.data?.building ? 3000 : 15000),
  });

  useEffect(() => {
    if (!projectId || !ragStatus) return;
    if (!ragStatus.graph_ready) return;
    if (ragStatus.building) return;

    const needsLexical = !ragStatus.lexical_index_built;
    const needsSemantic =
      ragStatus.embeddings_available && !ragStatus.semantic_index_built;

    if (!needsLexical && !needsSemantic) return;

    if (needsLexical && requestedLexical.current !== projectId) {
      requestedLexical.current = projectId;
      void api.ragEnsure(projectId).then(() => {
        qc.invalidateQueries({ queryKey: ["rag-status", projectId] });
        qc.invalidateQueries({ queryKey: ["knowledge-inventory", projectId] });
      });
      return;
    }

    if (needsSemantic && requestedSemantic.current !== projectId) {
      requestedSemantic.current = projectId;
      void api.ragEnsure(projectId).then(() => {
        qc.invalidateQueries({ queryKey: ["rag-status", projectId] });
      });
    }
  }, [projectId, ragStatus, qc]);

  useEffect(() => {
    requestedLexical.current = null;
    requestedSemantic.current = null;
  }, [projectId]);

  return ragStatus;
}
