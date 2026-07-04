import { useState } from "react";

import { useQuery, useQueryClient } from "@tanstack/react-query";

import { api } from "@/api/client";

import { ragModeLabel } from "@/lib/ragMode";
import { useWorkspaceStore } from "@/stores/workspaceStore";

import { ProductBrand } from "@/design-system/ProductBrand";
import { StatusChip } from "@/design-system/StatusChip";

import { Button } from "@/design-system/Button";



export function StatusBar() {

  const projectId = useWorkspaceStore((s) => s.projectId);

  const rootPath = useWorkspaceStore((s) => s.rootPath);

  const backendReady = useWorkspaceStore((s) => s.backendReady);

  const estateBuilding = useWorkspaceStore((s) => s.estateBuilding);

  const qc = useQueryClient();

  const [busy, setBusy] = useState(false);



  const { data: ws } = useQuery({

    queryKey: ["workspace", projectId],

    queryFn: () => api.workspace(projectId!),

    enabled: !!projectId && backendReady,

    refetchInterval: 60000,

  });



  const { data: estateStatus } = useQuery({

    queryKey: ["estate-status", projectId],

    queryFn: () => api.estateStatus(projectId!),

    enabled: !!projectId && (busy || estateBuilding),

    refetchInterval: busy || estateBuilding ? 2000 : false,

  });



  async function reindex() {

    if (!projectId) return;

    setBusy(true);

    try {

      await api.reindex(projectId);

      await api.estateBuild(projectId, true);

      for (let i = 0; i < 120; i++) {

        const st = await api.estateStatus(projectId);

        qc.setQueryData(["estate-status", projectId], st);

        if (!st.building) break;

        await new Promise((r) => setTimeout(r, 2000));

      }

    } finally {

      setBusy(false);

      qc.invalidateQueries({ queryKey: ["tree", projectId] });

      qc.invalidateQueries({ queryKey: ["workspace", projectId] });

      qc.invalidateQueries({ queryKey: ["subgraph", projectId] });

      qc.invalidateQueries({ queryKey: ["entry-program", projectId] });

      qc.invalidateQueries({ queryKey: ["dashboard", projectId] });

      qc.invalidateQueries({ queryKey: ["program-intel", projectId] });

      qc.invalidateQueries({ queryKey: ["jobs", projectId] });

    }

  }



  const { data: ragStatus } = useQuery({
    queryKey: ["rag-status", projectId],
    queryFn: () => api.ragStatus(projectId!),
    enabled: !!projectId && backendReady,
    refetchInterval: 15000,
  });

  const { data: memoryStatus } = useQuery({
    queryKey: ["memory-status", projectId],
    queryFn: () => api.memoryStatus(projectId!),
    enabled: !!projectId && backendReady,
    refetchInterval: 30000,
  });

  const indexing = busy || estateBuilding;

  const progress = estateStatus?.progress_pct;



  return (

    <footer className="relative z-10 flex h-8 shrink-0 items-center gap-3 border-t border-overlay bg-surface-panel/92 px-4 text-xs backdrop-blur-xl">
      <span className="pointer-events-none absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-interactive/25 to-transparent" />

      <ProductBrand size="sm" />

      <StatusChip status={backendReady ? "connected" : "offline"} label={backendReady ? "Connected" : "Offline"} />

      {rootPath && (

        <span className="truncate max-w-md font-mono text-[11px] text-cx-muted">{rootPath}</span>

      )}

      {ws && (

        <div className="hidden items-center gap-3 text-cx-muted md:flex">

          <span>{ws.file_count.toLocaleString()} files</span>

          <span className="text-cx-muted/40">·</span>

          <span>{ws.extension_count} types</span>

          <span className="text-cx-muted/40">·</span>

          <span>{String(ws.cache?.db_size_mb ?? "—")} MB cache</span>

        </div>

      )}

      {indexing && progress != null && (

        <StatusChip status="running" label={`Indexing ${progress}%`} />

      )}

      {projectId && ragStatus && (
        <StatusChip
          status={ragStatus.building ? "running" : ragStatus.vector_index_built ? "connected" : "offline"}
          label={ragModeLabel(undefined, ragStatus)}
        />
      )}

      {projectId && memoryStatus && (
        <StatusChip
          status={memoryStatus.ready ? "healthy" : "unknown"}
          label={memoryStatus.ready ? "Memory ready" : "Memory pending"}
        />
      )}

      {projectId && (

        <Button

          variant="ghost"

          size="sm"

          onClick={reindex}

          disabled={indexing}

          className="ml-auto text-cx-text hover:text-cx-muted"

        >

          {indexing ? "Re-indexing…" : "Re-index"}

        </Button>

      )}

    </footer>

  );

}


