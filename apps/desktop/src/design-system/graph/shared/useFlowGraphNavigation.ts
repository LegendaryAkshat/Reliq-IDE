import { useCallback } from "react";

import { useQuery } from "@tanstack/react-query";

import { api } from "@/api/client";
import { findFileInTree, openEntityInEditor } from "@/lib/workspaceActions";
import { useWorkspaceStore } from "@/stores/workspaceStore";

interface UseFlowGraphNavigationOptions {
  extMap?: Record<string, string>;
  onNavigateToLine?: (line: number) => void;
}

export function useFlowGraphNavigation({ extMap, onNavigateToLine }: UseFlowGraphNavigationOptions = {}) {
  const projectId = useWorkspaceStore((s) => s.projectId);
  const openFile = useWorkspaceStore((s) => s.openFile);

  const { data: tree } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId!),
    enabled: !!projectId,
  });

  const navigateToLine = useCallback(
    (line: number) => {
      if (line > 0) onNavigateToLine?.(line);
    },
    [onNavigateToLine],
  );

  const openRelatedFile = useCallback(
    (key: string, displayName?: string) => {
      const normalized = key.toLowerCase().replace(/\.[^.]+$/, "");
      const mappedPath = extMap?.[normalized] ?? extMap?.[key];
      if (mappedPath) {
        const name = displayName ?? mappedPath.split("/").pop() ?? mappedPath;
        const ext = name.includes(".") ? name.split(".").pop()! : "cbl";
        openFile({ path: mappedPath, name, ext });
        return true;
      }
      const match = findFileInTree(tree?.groups, displayName ?? key, "program");
      if (match) {
        openFile(match);
        return true;
      }
      return openEntityInEditor(tree?.groups, displayName ?? key, "program", openFile);
    },
    [extMap, openFile, tree?.groups],
  );

  const openRelatedPath = useCallback(
    (path: string, name: string) => {
      const ext = name.includes(".") ? name.split(".").pop()! : path.split(".").pop() ?? "cbl";
      openFile({ path, name, ext });
    },
    [openFile],
  );

  return { navigateToLine, openRelatedFile, openRelatedPath };
}
