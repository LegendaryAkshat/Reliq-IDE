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

      <div className="rounded-xl border border-white/5 bg-surface-card shadow-elevation-2 overflow-hidden">

        <div className="border-b border-white/[0.06] px-4 py-2.5 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">API Log</div>

        <div className="font-mono text-xs">

          {API_ENDPOINTS.map((endpoint, i) => (

            <div

              key={endpoint}

              className={cn(

                "flex items-center justify-between px-4 py-2.5 transition-colors hover:bg-white/[0.03]",

                i % 2 === 0 && "bg-white/[0.01]",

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


