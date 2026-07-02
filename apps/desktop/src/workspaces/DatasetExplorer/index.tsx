import { useQuery } from "@tanstack/react-query";

import { Database, Loader2 } from "lucide-react";

import { useState, useEffect } from "react";

import { api } from "@/api/client";

import { DatasetEstatePanel } from "@/components/DatasetEstatePanel";
import { ShellPanels } from "@/design-system/ShellPanels";

import { AICard } from "@/design-system/AICard";

import { EmptyState } from "@/design-system/EmptyState";

import { FilePreviewPanel, previewKindLabel, resolvePreviewKind } from "@/design-system/FilePreviewPanel";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";

import { StatusBadge } from "@/design-system/StatusBadge";

import { showToast } from "@/lib/toast";

type DatasetItem = {
  id: string;
  name: string;
  kind: string;
  path?: string;
  source_files?: string[];
};

export function DatasetExplorerWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const selectedEntity = useWorkspaceStore((s) => s.selectedEntity);
  const openFile = useWorkspaceStore((s) => s.openFile);
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);
  const [selected, setSelected] = useState<DatasetItem | null>(null);
  const [bottomOpen, setBottomOpen] = useState(false);

  const bottomTab = useWorkspaceStore((s) => s.bottomPanelTab);
  const setBottomTab = useWorkspaceStore((s) => s.setBottomPanelTab);

  const { data, isLoading } = useQuery({
    queryKey: ["datasets", projectId],
    queryFn: () => api.datasetsExplorer(projectId),
    enabled: !!projectId,
  });

  useEffect(() => {
    if (!selectedEntity || !data?.groups) return;
    for (const g of data.groups) {
      const match = g.items.find((item) => item.name.toUpperCase() === selectedEntity.name.toUpperCase());
      if (match) {
        setSelected(match);
        break;
      }
    }
  }, [selectedEntity, data?.groups]);

  const { data: detail, isLoading: detailLoading } = useQuery({
    queryKey: ["dataset-detail", projectId, selected?.name],
    queryFn: () => api.datasetDetail(projectId, selected!.name),
    enabled: !!projectId && !!selected?.name,
  });

  const { data: fileData, isLoading: fileLoading } = useQuery({
    queryKey: ["file", projectId, selected?.path],
    queryFn: () => api.file(projectId, selected!.path!),
    enabled: !!projectId && !!selected?.path,
  });

  const { data: refsData } = useQuery({
    queryKey: ["file-refs", projectId, selected?.path],
    queryFn: () => api.fileReferences(projectId, selected!.path!),
    enabled: !!projectId && !!selected?.path && bottomOpen,
  });

  const { data: permsData } = useQuery({
    queryKey: ["dataset-perms", projectId, selected?.name],
    queryFn: () => api.datasetPermissions(projectId, selected!.name),
    enabled: !!projectId && !!selected?.name && bottomOpen && bottomTab === "perms",
  });

  function openJclSource(path: string) {
    const name = path.split(/[/\\]/).pop() ?? path;
    const ext = name.includes(".") ? name.split(".").pop()! : "jcl";
    openFile({ path, name, ext });
    setActiveWorkspace("editor");
  }

  function openInGraph() {
    if (!selected) return;
    setGraphCenter({ kind: "dataset", name: selected.name, id: selected.id });
    setActiveWorkspace("dependency");
    showToast(`Graph centered on ${selected.name}`, "success");
  }

  const left = (
    <div className="flex h-full flex-col overflow-hidden">
      <div className="border-b border-overlay px-4 py-3 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">
        Dataset Explorer
      </div>
      <div className="flex-1 overflow-auto p-2">
        {isLoading ? (
          <div className="flex justify-center p-4">
            <Loader2 className="animate-spin text-cx-muted" />
          </div>
        ) : !(data?.groups ?? []).some((g) => g.items.some((i) => i.kind === "dataset")) ? (
          <p className="px-2 py-4 text-center text-xs text-cx-muted">
            No datasets found in the estate index. Rebuild the estate after indexing JCL with DD statements.
          </p>
        ) : (
          (data?.groups ?? []).map((g) => {
            const items = g.items.filter((item) => item.kind === "dataset");
            if (!items.length) return null;
            return (
              <div key={g.library} className="mb-3">
                <div className="px-2 py-1.5 text-[10px] font-bold uppercase tracking-wider text-cx-muted">
                  {g.library}
                </div>
                {items.map((item) => (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => setSelected(item)}
                    className={cn(
                      "flex w-full items-center gap-2 truncate rounded-md px-2 py-1.5 text-left text-xs font-mono transition-colors",
                      selected?.id === item.id ? "bg-overlay-muted text-cx-text" : "hover:bg-overlay-hover",
                    )}
                  >
                    <Database size={12} className="shrink-0 opacity-50" />
                    {item.name}
                  </button>
                ))}
              </div>
            );
          })
        )}
      </div>
    </div>
  );

  const previewKind = fileData ? resolvePreviewKind(fileData) : null;
  const hasLocalFile = !!selected?.path && !!fileData;

  const center = !selected ? (
    <EmptyState
      title="No dataset selected"
      description="Select a dataset from the tree to view JCL references and estate metadata"
      icon={<Database size={28} className="text-cx-muted/40" />}
    />
  ) : hasLocalFile ? (
    fileLoading ? (
      <div className="flex h-full items-center justify-center">
        <Loader2 className="animate-spin text-cx-muted" />
      </div>
    ) : (
      <div className="flex h-full min-w-0 flex-col">
        <div className="flex min-w-0 items-center justify-between gap-3 border-b border-overlay bg-surface-panel/80 px-4 py-2.5">
          <div className="flex min-w-0 items-center gap-2">
            <span className="truncate font-mono text-sm font-medium">{selected.name}</span>
            {previewKind && (
              <StatusBadge
                status={previewKind === "binary" ? "warning" : "healthy"}
                label={previewKindLabel(previewKind)}
                animated={false}
              />
            )}
          </div>
          <button
            type="button"
            onClick={() => setBottomOpen((v) => !v)}
            className="shrink-0 rounded-lg border border-overlay-strong bg-surface-card/90 px-2.5 py-1.5 text-[10px] text-cx-muted hover:text-cx-text"
          >
            {bottomOpen ? "Hide references" : "Show references"}
          </button>
        </div>
        <div className="min-h-0 flex-1">
          <FilePreviewPanel file={fileData!} readOnly />
        </div>
      </div>
    )
  ) : (
    <div className="flex h-full min-w-0 flex-col">
      <div className="flex shrink-0 items-center justify-end border-b border-overlay bg-surface-panel/80 px-4 py-2.5">
        <button
          type="button"
          onClick={() => setBottomOpen((v) => !v)}
          className="shrink-0 rounded-lg border border-overlay-strong bg-surface-card/90 px-2.5 py-1.5 text-[10px] text-cx-muted hover:text-cx-text"
        >
          {bottomOpen ? "Hide references" : "Show references"}
        </button>
      </div>
      <div className="min-h-0 flex-1">
        <DatasetEstatePanel
          name={selected.name}
          detail={detail}
          isLoading={detailLoading}
          onOpenJcl={openJclSource}
          onOpenGraph={openInGraph}
        />
      </div>
    </div>
  );

  const right = (
    <div className="space-y-3 p-4">
      <SectionLabel>Dataset metadata</SectionLabel>
      {selected ? (
        <AICard title={selected.name}>
          <dl className="space-y-2 text-xs">
            <div>
              <dt className="text-cx-muted">Type</dt>
              <dd className="font-mono text-cx-text">Mainframe DSN</dd>
            </div>
            <div>
              <dt className="text-cx-muted">Library</dt>
              <dd className="font-mono text-cx-text">
                {String(detail?.properties?.library ?? selected.name.split(".")[0] ?? "—")}
              </dd>
            </div>
            <div>
              <dt className="text-cx-muted">JCL references</dt>
              <dd className="text-cx-text">{detail?.usage_count ?? "—"}</dd>
            </div>
            <div>
              <dt className="text-cx-muted">Local sample file</dt>
              <dd className="truncate font-mono text-cx-text">{selected.path ?? detail?.local_file ?? "None"}</dd>
            </div>
          </dl>
        </AICard>
      ) : (
        <AICard title="Properties">No selection</AICard>
      )}
    </div>
  );

  const bottom = (
    <BottomPanelTabs
      tabs={[
        { id: "refs", label: "References" },
        { id: "perms", label: "Permissions" },
      ]}
      active={bottomTab}
      onChange={setBottomTab}
    >
      {bottomTab === "refs" && (
        <div className="space-y-1 text-xs font-mono text-cx-muted">
          {selected?.path ? (
            refsData?.dependents?.length || refsData?.dependencies?.length ? (
              <>
                {(refsData!.dependents ?? []).map((r: Record<string, unknown>, i: number) => (
                  <p key={`d-${i}`}>→ uses {String(r.to_name ?? r.name ?? "entity")}</p>
                ))}
                {(refsData!.dependencies ?? []).map((r: Record<string, unknown>, i: number) => (
                  <p key={`u-${i}`}>← used by {String(r.from_name ?? r.name ?? "entity")}</p>
                ))}
              </>
            ) : (
              <p>No direct file references found in the estate index.</p>
            )
          ) : (detail?.dependents?.length ?? 0) > 0 ? (
            detail!.dependents.map((ref, i) => (
              <p key={`${ref.id}-${i}`}>
                {ref.rel_type} · {ref.name} ({ref.kind})
                {ref.source_file ? ` · ${ref.source_file}${ref.line ? `:${ref.line}` : ""}` : ""}
              </p>
            ))
          ) : (
            <p>No JCL references found for this dataset in the estate.</p>
          )}
        </div>
      )}
      {bottomTab === "perms" && (
        <div className="text-xs text-cx-muted">
          {!selected ? (
            <p>Select a dataset to view permissions.</p>
          ) : (
            <>
              <p className="mb-2 font-medium text-cx-text">{permsData?.label ?? "Simulated ACL (dev)"}</p>
              <ul className="space-y-1 font-mono">
                {(permsData?.entries ?? []).map((e, i) => (
                  <li key={i}>
                    {e.principal}: {e.access}
                  </li>
                ))}
              </ul>
            </>
          )}
        </div>
      )}
    </BottomPanelTabs>
  );

  return (
    <ShellPanels
      left={left}
      center={center}
      right={right}
      bottom={bottomOpen ? bottom : undefined}
      background="editor"
      bottomOpen={bottomOpen}
      rightOpen
    />
  );
}
