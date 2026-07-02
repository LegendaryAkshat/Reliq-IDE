import { useQuery } from "@tanstack/react-query";
import { Loader2, Target } from "lucide-react";
import { api } from "@/api/client";
import { PanelScrollArea } from "@/design-system/PanelScrollArea";
import { ShellPanels } from "@/design-system/ShellPanels";
import { AICard } from "@/design-system/AICard";
import { Card } from "@/design-system/Card";
import { PageHeader } from "@/design-system/PageHeader";
import { Button } from "@/design-system/Button";
import { SectionLabel } from "@/design-system/SectionLabel";
import { useWorkspaceStore } from "@/stores/workspaceStore";

interface EntryPoint {
  type?: string;
  name?: string;
  program?: string;
  score?: number;
  confidence_label?: string;
  reasons?: string[];
  graph_paths?: string[];
  source_files?: string[];
}

export function EntryPointsWorkspace() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const setGraphCenter = useWorkspaceStore((s) => s.setGraphCenter);
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);

  const { data, isLoading, refetch } = useQuery({
    queryKey: ["entry-points", projectId],
    queryFn: () => api.findEntryPoints(projectId, 30),
    enabled: !!projectId,
  });

  const entryPoints = (data?.entry_points as EntryPoint[]) ?? [];

  const center = (
    <PanelScrollArea className="p-8 animate-fade-in">
      <PageHeader
        title="Entry Points"
        subtitle="Scored root programs and JCL jobs for estate discovery"
        actions={
          <Button variant="secondary" size="sm" onClick={() => refetch()}>
            Refresh
          </Button>
        }
      />
      {isLoading ? (
        <div className="flex justify-center py-16"><Loader2 className="animate-spin text-cx-muted" /></div>
      ) : (
        <div className="space-y-3">
          <p className="text-sm text-cx-muted mb-4">
            Found {String(data?.count ?? entryPoints.length)} entry points · {String(data?.processing_time_ms ?? 0)} ms
          </p>
          {entryPoints.map((ep, i) => (
            <Card key={i} padding="md" hover className="cursor-pointer" onClick={() => {
              const name = String(ep.program ?? ep.name ?? "");
              const kind = ep.type?.toLowerCase().includes("jcl") ? "jcl_job" : "program";
              setGraphCenter({ kind, name: name.replace(/\.[^.]+$/, "").toUpperCase() });
              setActiveWorkspace("dependency");
            }}>
              <div className="flex items-start justify-between gap-4">
                <div>
                  <p className="font-mono font-semibold text-cx-text">{ep.type}: {ep.name}</p>
                  {ep.program && ep.program !== ep.name && (
                    <p className="text-xs text-cx-muted mt-1">Program: {ep.program}</p>
                  )}
                  {ep.reasons?.length ? (
                    <p className="text-xs text-cx-muted mt-2">{ep.reasons.join(" · ")}</p>
                  ) : null}
                  {ep.graph_paths?.length ? (
                    <p className="font-mono text-[10px] text-cx-muted mt-1">{ep.graph_paths.join(" → ")}</p>
                  ) : null}
                </div>
                <div className="text-right shrink-0">
                  <div
                    className="text-lg font-semibold text-cx-text cursor-help"
                    title={ep.reasons?.length ? `Score factors: ${ep.reasons.join("; ")}` : "Composite entry-point score from graph topology"}
                  >
                    {ep.score?.toFixed(2) ?? "—"}
                  </div>
                  <div className="text-[10px] uppercase text-cx-muted">{ep.confidence_label ?? "score"}</div>
                </div>
              </div>
            </Card>
          ))}
          {!entryPoints.length && <p className="text-cx-muted text-sm">No entry points found. Build the estate first.</p>}
        </div>
      )}
    </PanelScrollArea>
  );

  const right = (
    <div className="p-4 space-y-3">
      <SectionLabel>Discovery AI</SectionLabel>
      <AICard title="Entry Point Analysis" confidence={88}>
        Entry points are programs and jobs with high inbound scores or no callers — ideal starting points for investigation.
      </AICard>
    </div>
  );

  return (
    <ShellPanels
      left={
        <div className="p-4 text-xs">
          <Target size={16} className="text-cx-muted mb-2" />
          <p className="text-cx-muted">Click an entry point to open its dependency graph.</p>
        </div>
      }
      center={center}
      right={right}
      background="investigation"
      rightOpen
    />
  );
}
