import { useQuery } from "@tanstack/react-query";

import { ArrowRight, Briefcase, Code2, GitBranch, Sparkles, Zap } from "lucide-react";

import { api } from "@/api/client";

import { MetricCard } from "@/design-system/MetricCard";

import { Card } from "@/design-system/Card";

import { PageHeader } from "@/design-system/PageHeader";

import { AICard } from "@/design-system/AICard";

import { Button } from "@/design-system/Button";

import { StatusChip } from "@/design-system/StatusChip";

import { useWorkspaceStore } from "@/stores/workspaceStore";



export function WorkspaceDashboard() {

  const projectId = useWorkspaceStore((s) => s.projectId)!;

  const rootPath = useWorkspaceStore((s) => s.rootPath);

  const setWs = useWorkspaceStore((s) => s.setActiveWorkspace);

  const estateBuilding = useWorkspaceStore((s) => s.estateBuilding);



  const { data: estateStatus } = useQuery({

    queryKey: ["estate-status", projectId],

    queryFn: () => api.estateStatus(projectId),

    enabled: !!projectId,

    refetchInterval: estateBuilding ? 2000 : 10000,

  });



  const { data, isLoading } = useQuery({

    queryKey: ["dashboard", projectId],

    queryFn: () => api.dashboard(projectId),

    enabled: !!projectId,

    refetchInterval: estateBuilding ? 5000 : 30000,

  });



  const inv = (data?.inventory ?? {}) as Record<string, unknown>;

  const estate = (data?.estate ?? {}) as Record<string, unknown>;

  const entityCount = Number(estate.entity_count ?? estateStatus?.entity_count ?? 0);



  const cards = [

    { id: "editor" as const, title: "Code Editor", desc: "COBOL/JCL with flow analysis", icon: Code2, color: "text-cx-muted" },

    { id: "dependency" as const, title: "Dependency Graph", desc: "Visual architecture map", icon: GitBranch, color: "text-cx-muted" },

    { id: "program" as const, title: "Program Explorer", desc: "Semantic program intelligence", icon: Sparkles, color: "text-cx-muted" },

    { id: "jobs" as const, title: "Job Explorer", desc: "Mission control for batch", icon: Briefcase, color: "text-cx-warning" },

  ];



  const quickActions = [

    { label: "Open Editor", ws: "editor" as const },

    { label: "Run Investigation", ws: "investigation" as const },

    { label: "View Jobs", ws: "jobs" as const },

  ];



  return (

    <div className="h-full overflow-auto workspace-bg-dashboard animate-fade-in">

      <div className="mx-auto max-w-5xl px-8 py-8">

        <PageHeader

          title="Workspace Dashboard"

          subtitle={rootPath ?? undefined}

          gradient

          actions={

            estateBuilding ? (

              <StatusChip status="running" label={`Building ${estateStatus?.progress_pct ?? 0}%`} />

            ) : entityCount > 0 ? (

              <StatusChip status="healthy" label="Estate Ready" />

            ) : null

          }

        />



        {estateBuilding && estateStatus?.current_file && (

          <p className="-mt-4 mb-6 truncate font-mono text-xs text-cx-muted">{estateStatus.current_file}</p>

        )}



        <div className="mb-8 grid grid-cols-2 gap-4 md:grid-cols-4">

          <MetricCard label="Files" value={isLoading ? "…" : (data?.file_count ?? 0).toLocaleString()} icon={<Code2 size={16} />} />

          <MetricCard label="Programs" value={isLoading ? "…" : String(inv.programs ?? 0)} icon={<Sparkles size={16} />} />

          <MetricCard label="Entities" value={isLoading ? "…" : entityCount.toLocaleString()} trend={entityCount > 0 ? "up" : "neutral"} trendLabel="Indexed" />

          <MetricCard label="Dependencies" value={isLoading ? "…" : String(estate.edge_count ?? 0)} icon={<GitBranch size={16} />} />

        </div>



        <div className="mb-6 flex flex-wrap gap-2">

          {quickActions.map(({ label, ws }) => (

            <Button key={ws} variant="secondary" size="sm" onClick={() => setWs(ws)}>

              <Zap size={14} /> {label}

            </Button>

          ))}

        </div>



        {!estateBuilding && entityCount > 0 && (
          <div className="mb-8">
            <AICard title="Suggested next steps" confidence={87} tools={["graph-rag"]}>
              <p className="text-sm text-cx-text/80">
                Estate indexed with {entityCount.toLocaleString()} entities.
              </p>
              <div className="mt-3 flex flex-wrap gap-2">
                <Button variant="secondary" size="sm" onClick={() => setWs("program")}>
                  Program Explorer
                </Button>
                <Button variant="secondary" size="sm" onClick={() => setWs("dependency")}>
                  Dependency Graph
                </Button>
              </div>
            </AICard>
          </div>
        )}



        <h2 className="mb-4 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">Hero Workspaces</h2>

        <div className="grid gap-4 md:grid-cols-2">

          {cards.map(({ id, title, desc, icon: Icon, color }) => (

            <Card key={id} hover padding="lg" className="group cursor-pointer text-left" onClick={() => setWs(id)}>

              <button type="button" className="flex w-full items-start gap-4 text-left" onClick={() => setWs(id)}>

                <div className={`rounded-xl border border-white/5 bg-white/[0.03] p-3 ${color} transition-transform group-hover:scale-105`}>

                  <Icon size={22} />

                </div>

                <div className="flex-1">

                  <div className="font-semibold tracking-tight text-cx-text">{title}</div>

                  <div className="mt-1 text-sm text-cx-muted">{desc}</div>

                </div>

                <ArrowRight size={18} className="mt-1 text-cx-muted transition-all group-hover:translate-x-1 group-hover:text-cx-text" />

              </button>

            </Card>

          ))}

        </div>

      </div>

    </div>

  );

}


