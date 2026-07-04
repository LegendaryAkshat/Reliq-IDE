import { useQuery } from "@tanstack/react-query";

import { Activity, Loader2 } from "lucide-react";

import { api } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { MetricCard } from "@/design-system/MetricCard";

import { AICard } from "@/design-system/AICard";

import { PageHeader } from "@/design-system/PageHeader";

import { StatusChip } from "@/design-system/StatusChip";

import { useWorkspaceStore } from "@/stores/workspaceStore";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";



const API_ENDPOINTS = [

  "GET /health",

  "GET /v1/projects/:id/dependency/subgraph",

  "GET /v1/projects/:id/jobs/explorer",

  "GET /v1/projects/:id/program/intelligence",

  "GET /v1/projects/:id/datasets/explorer",

];



export function DiagnosticsWorkspace() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;

  const backendReady = useWorkspaceStore((s) => s.backendReady);



  const { data: health, isLoading } = useQuery({

    queryKey: ["health"],

    queryFn: () => api.health(),

    refetchInterval: 10000,

  });



  const { data: dash } = useQuery({

    queryKey: ["dashboard", projectId],

    queryFn: () => api.dashboard(projectId),

    enabled: !!projectId,

  });

  const { data: memoryStatus } = useQuery({
    queryKey: ["memory-status", projectId],
    queryFn: () => api.memoryStatus(projectId),
    enabled: !!projectId,
  });



  const cache = (dash?.cache ?? {}) as Record<string, unknown>;



  const center = (

    <div className="p-8 overflow-auto animate-fade-in">

      <PageHeader

        title="Runtime Diagnostics"

        subtitle="API health, cache metrics, and performance"

        actions={<Activity size={20} className="text-cx-muted" />}

      />

      <div className="mb-8 grid grid-cols-2 gap-4 md:grid-cols-4">

        <MetricCard label="Backend" value={backendReady ? "Online" : "Offline"} trend={backendReady ? "up" : "down"} />

        <MetricCard label="API Status" value={isLoading ? "…" : health?.status ?? "—"} />

        <MetricCard label="Cache (MB)" value={String(cache.db_size_mb ?? "—")} />

        <MetricCard label="Entities" value={String((dash?.estate as Record<string, unknown>)?.entity_count ?? 0)} />

      </div>

      <div className="rounded-xl border border-overlay bg-surface-card shadow-elevation-2 overflow-hidden">

        <div className="border-b border-overlay px-4 py-2.5 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">API Log</div>

        <div className="font-mono text-xs">

          {API_ENDPOINTS.map((endpoint, i) => (

            <div

              key={endpoint}

              className={cn(

                "flex items-center justify-between px-4 py-2.5 transition-colors hover:bg-overlay-subtle",

                i % 2 === 0 && "bg-overlay-subtle",

              )}

            >

              <span className="text-cx-muted">{endpoint}</span>

              {endpoint.includes("/health") ? (

                <StatusChip status={health?.status === "ok" ? "healthy" : "unknown"} label={health?.status ?? "pending"} />

              ) : (

                <span className="text-cx-muted/50">—</span>

              )}

            </div>

          ))}

        </div>

      </div>

      {isLoading && <Loader2 className="animate-spin mt-4 text-cx-muted" />}

      <div className="mt-8 rounded-xl border border-overlay bg-surface-card shadow-elevation-2 overflow-hidden">
        <div className="border-b border-overlay px-4 py-2.5 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">
          Execution Memory
        </div>
        <div className="grid gap-4 p-4 text-sm md:grid-cols-2">
          <div className="flex items-center justify-between gap-4">
            <span className="text-cx-muted">Database</span>
            <StatusChip
              status={memoryStatus?.ready ? "healthy" : "unknown"}
              label={memoryStatus?.ready ? "Ready" : "Pending"}
            />
          </div>
          <div className="flex items-center justify-between gap-4">
            <span className="text-cx-muted">Migration</span>
            <span className="font-mono text-xs">{memoryStatus?.migration_version ?? "—"}</span>
          </div>
          <div className="flex items-center justify-between gap-4">
            <span className="text-cx-muted">Runs</span>
            <span>{memoryStatus?.run_count ?? 0}</span>
          </div>
          <div className="flex items-center justify-between gap-4">
            <span className="text-cx-muted">Execution Artifacts</span>
            <span>{memoryStatus?.artifact_count ?? 0}</span>
          </div>
          <div className="col-span-full">
            <span className="text-cx-muted">Path</span>
            <p className="mt-1 break-all font-mono text-xs">{memoryStatus?.db_path ?? "—"}</p>
          </div>
        </div>
      </div>

      <div className="mt-8 rounded-xl border border-overlay bg-surface-card shadow-elevation-2 overflow-hidden">
        <div className="border-b border-overlay px-4 py-2.5 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">
          Deferred live-mainframe integrations
        </div>
        <div className="space-y-2 p-4 text-sm text-cx-muted">
          <p>
            The following backend routes require an active TN3270/FTP session and are intentionally not wired in the
            IDE yet:
          </p>
          <ul className="list-inside list-disc space-y-1 font-mono text-xs">
            <li>/datasets (live browse), /datasets/&#123;name&#125;/members, /datasets/&#123;name&#125;/canonical</li>
            <li>/jobs (JES list), /jobs/submit-and-wait, /jobs/&#123;id&#125;/dds</li>
            <li>/terminal/cics, /terminal/wait-for</li>
          </ul>
          <p className="text-xs">Estate-indexed analysis features (programs, graphs, AI, memory) are fully integrated.</p>
        </div>
      </div>
    </div>

  );



  const right = (

    <div className="p-4">

      <SectionLabel className="mb-3">Performance</SectionLabel>

      <AICard title="Engine Status" confidence={94}>

        Local analysis engine. No external mainframe connection required for diagnostics.

      </AICard>

    </div>

  );



  return <ShellPanels left={<div className="p-4 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Diagnostics</div>} center={center} right={right} background="investigation" rightOpen />;

}


