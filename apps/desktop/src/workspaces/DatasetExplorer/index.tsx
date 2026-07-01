import { useQuery } from "@tanstack/react-query";

import { Database, Loader2 } from "lucide-react";

import { useState, useEffect } from "react";

import { api } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { AICard } from "@/design-system/AICard";

import { EmptyState } from "@/design-system/EmptyState";

import { FilePreviewPanel, previewKindLabel, resolvePreviewKind } from "@/design-system/FilePreviewPanel";

import { BottomPanelTabs } from "@/shell/BottomPanel";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";

import { StatusBadge } from "@/design-system/StatusBadge";



export function DatasetExplorerWorkspace() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const selectedEntity = useWorkspaceStore((s) => s.selectedEntity);
  const [selected, setSelected] = useState<{ id: string; name: string; path?: string; kind: string } | null>(null);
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



  const { data: fileData, isLoading: fileLoading } = useQuery({

    queryKey: ["file", projectId, selected?.path],

    queryFn: () => api.file(projectId, selected!.path!),

    enabled: !!projectId && !!selected?.path,

  });



  const left = (

    <div className="flex h-full flex-col overflow-hidden">

      <div className="border-b border-overlay px-4 py-3 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Dataset Explorer</div>

      <div className="flex-1 overflow-auto p-2">

        {isLoading ? <div className="flex justify-center p-4"><Loader2 className="animate-spin text-cx-muted" /></div> : (

          (data?.groups ?? []).map((g: { library: string; items: { id: string; name: string; kind: string; path?: string }[] }) => (

            <div key={g.library} className="mb-3">

              <div className="px-2 py-1.5 text-[10px] font-bold uppercase tracking-wider text-cx-muted">{g.library}</div>

              {g.items.map((item) => (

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

          ))

        )}

      </div>

    </div>

  );



  const previewKind = fileData ? resolvePreviewKind(fileData) : null;

  const center = !selected ? (

    <EmptyState

      title="No dataset selected"

      description="Select a dataset from the tree to preview contents and metadata"

      icon={<Database size={28} className="text-cx-muted/40" />}

    />

  ) : fileLoading ? (

    <div className="flex h-full items-center justify-center"><Loader2 className="animate-spin text-cx-muted" /></div>

  ) : selected.path && fileData ? (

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

        <FilePreviewPanel file={fileData} readOnly />

      </div>

    </div>

  ) : (

    <div className="p-8 animate-fade-in">

      <h2 className="text-xl font-semibold tracking-tight font-mono">{selected.name}</h2>

      <p className="mt-2 text-sm text-cx-muted">Estate entity · {selected.kind}</p>

      <AICard title="Dataset Intelligence" confidence={83} className="mt-6">

        Referenced in JCL and COBOL programs. Use Dependency Graph for lineage.

      </AICard>

    </div>

  );



  const right = (

    <div className="p-4 space-y-3">

      <SectionLabel>Metadata AI</SectionLabel>

      <AICard title="Properties" confidence={90}>

        {selected ? `${selected.name} (${selected.kind})` : "No selection"}

      </AICard>

    </div>

  );



  const bottom = (
    <BottomPanelTabs tabs={[{ id: "refs", label: "References" }, { id: "perms", label: "Permissions" }]} active={bottomTab} onChange={setBottomTab}>
      {bottomTab === "refs" && (
        <p className="text-xs font-mono text-cx-muted">
          {selected ? `${selected.name} (${selected.kind}) — referenced in JCL and COBOL via estate graph.` : "Select a dataset to view references."}
        </p>
      )}
      {bottomTab === "perms" && (
        <p className="text-xs text-cx-muted">
          {selected ? `Mock permissions: READ/WRITE for BATCH, READ for CICSUSR on ${selected.name}.` : "Select a dataset to view permissions."}
        </p>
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

