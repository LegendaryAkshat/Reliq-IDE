import { useQuery } from "@tanstack/react-query";

import {
  Activity,
  ArrowRight,
  BookOpen,
  Brain,
  Briefcase,
  Code2,
  Database,
  GitBranch,
  Play,
  Plug,
  ScrollText,
  Search,
  Settings,
  Sparkles,
  Target,
  Terminal,
  Zap,
  FolderTree,
  LayoutDashboard,
  Radar,
} from "lucide-react";

import { api } from "@/api/client";

import { MetricCard } from "@/design-system/MetricCard";

import { Card } from "@/design-system/Card";

import { PageHeader } from "@/design-system/PageHeader";

import { AICard } from "@/design-system/AICard";

import { Button } from "@/design-system/Button";

import { StatusChip } from "@/design-system/StatusChip";

import { useWorkspaceStore, type WorkspaceId } from "@/stores/workspaceStore";

import { startGuidedTour } from "@/lib/demoMode";
import { ragModeLabel } from "@/lib/ragMode";

type WorkspaceCard = {
  id: WorkspaceId;
  title: string;
  desc: string;
  icon: typeof Code2;
  color: string;
};

const WORKSPACE_SECTIONS: { label: string; cards: WorkspaceCard[] }[] = [
  {
    label: "Overview",
    cards: [
      { id: "dashboard", title: "Dashboard", desc: "Estate metrics and workspace hub", icon: LayoutDashboard, color: "text-cx-muted" },
    ],
  },
  {
    label: "Develop",
    cards: [
      { id: "editor", title: "Code Editor", desc: "COBOL/JCL with flow analysis", icon: Code2, color: "text-cx-muted" },
      { id: "program", title: "Program Explorer", desc: "Semantic program intelligence", icon: FolderTree, color: "text-cx-muted" },
      { id: "dependency", title: "Dependency Graph", desc: "Program brief + visual map", icon: GitBranch, color: "text-cx-muted" },
      { id: "search", title: "Search", desc: "Business logic and file search", icon: Search, color: "text-cx-muted" },
    ],
  },
  {
    label: "Operations",
    cards: [
      { id: "jobs", title: "Job Explorer", desc: "Batch mission control", icon: Briefcase, color: "text-cx-warning" },
      { id: "spool", title: "Spool Viewer", desc: "JCL and SYSOUT inspection", icon: ScrollText, color: "text-cx-muted" },
      { id: "terminal", title: "Terminal", desc: "TN3270 session", icon: Terminal, color: "text-cx-muted" },
      { id: "dataset", title: "Datasets", desc: "Dataset browser and preview", icon: Database, color: "text-cx-muted" },
    ],
  },
  {
    label: "Intelligence",
    cards: [
      { id: "investigation", title: "AI Investigation", desc: "Question → evidence → impact", icon: Sparkles, color: "text-interactive" },
      { id: "impact", title: "Impact Analysis", desc: "Blast radius across the estate", icon: Radar, color: "text-cx-muted" },
      { id: "execution-memory", title: "Execution Memory", desc: "Reuse metrics and execution artifacts", icon: Brain, color: "text-interactive" },
      { id: "entrypoints", title: "Entry Points", desc: "High-impact program entry", icon: Target, color: "text-cx-muted" },
      { id: "knowledge", title: "Knowledge Base", desc: "Estate inventory and Neo4j export", icon: BookOpen, color: "text-cx-muted" },
    ],
  },
  {
    label: "System",
    cards: [
      { id: "connection", title: "Connections", desc: "Mainframe LPAR connections", icon: Plug, color: "text-cx-muted" },
      { id: "settings", title: "Settings", desc: "IDE preferences", icon: Settings, color: "text-cx-muted" },
      { id: "diagnostics", title: "Diagnostics", desc: "Health and cache stats", icon: Activity, color: "text-cx-muted" },
    ],
  },
];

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

  const { data: health } = useQuery({
    queryKey: ["health"],
    queryFn: () => api.health(),
  });

  const { data: ragStatus } = useQuery({
    queryKey: ["rag-status", projectId],
    queryFn: () => api.ragStatus(projectId),
    enabled: !!projectId,
  });

  const ragLabel = ragModeLabel(health, ragStatus);

  const { data, isLoading } = useQuery({
    queryKey: ["dashboard", projectId],
    queryFn: () => api.dashboard(projectId),
    enabled: !!projectId,
    refetchInterval: estateBuilding ? 5000 : 30000,
  });

  const inv = (data?.inventory ?? {}) as Record<string, unknown>;
  const estate = (data?.estate ?? {}) as Record<string, unknown>;
  const entityCount = Number(estate.entity_count ?? estateStatus?.entity_count ?? 0);
  const topPrograms = (data?.top_programs ?? []) as { name: string; fan_in?: number }[];

  const quickActions: { label: string; ws: WorkspaceId }[] = [
    { label: "Program Brief", ws: "dependency" },
    { label: "Open Editor", ws: "editor" },
    { label: "Run Investigation", ws: "investigation" },
    { label: "View Jobs", ws: "jobs" },
    { label: "Knowledge Base", ws: "knowledge" },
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

        {entityCount > 0 && !estateBuilding && (
          <Card padding="lg" elevated hover className="relative mb-8 overflow-hidden border-interactive/30 bg-gradient-to-br from-interactive/[0.06] via-surface-card to-cx-ai/[0.04]">
            <div className="flex flex-wrap items-center justify-between gap-4">
              <div>
                <h2 className="text-base font-semibold text-cx-text">Estate ready</h2>
                <p className="mt-1 text-sm text-cx-muted">
                  {entityCount.toLocaleString()} entities indexed across the full IDE.
                </p>
              </div>
              <Button size="lg" className="gap-2" onClick={startGuidedTour}>
                <Play size={18} /> Start guided tour
              </Button>
            </div>
          </Card>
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
            <AICard
              title="Estate intelligence"
              subtitle={ragLabel}
              confidence={87}
              tools={
                health?.embeddings_available && ragStatus?.vector_index_built
                  ? ["graph-rag", "embeddings"]
                  : ragStatus?.vector_index_built
                    ? ["graph-rag", "lexical"]
                    : ["graph-rag"]
              }
            >
              <p className="text-sm text-cx-text/80">
                {entityCount.toLocaleString()} entities · {String(estate.edge_count ?? 0)} dependency edges.
              </p>
              {topPrograms.length > 0 ? (
                <ul className="mt-3 space-y-1 text-sm text-cx-muted">
                  {topPrograms.slice(0, 3).map((p) => (
                    <li key={p.name}>
                      <button
                        type="button"
                        className="font-mono text-interactive hover:underline"
                        onClick={() => setWs("dependency")}
                      >
                        {p.name}
                      </button>
                      {p.fan_in != null && ` — fan-in ${p.fan_in}`}
                    </li>
                  ))}
                </ul>
              ) : (
                <p className="mt-2 text-xs text-cx-muted">Open Program Explorer for high fan-in programs.</p>
              )}
            </AICard>
          </div>
        )}

        {WORKSPACE_SECTIONS.map((section) => (
          <div key={section.label} className="mb-8">
            <h2 className="mb-4 text-[11px] font-semibold uppercase tracking-wider text-cx-muted">{section.label}</h2>
            <div className="grid gap-4 md:grid-cols-2">
              {section.cards.map(({ id, title, desc, icon: Icon, color }) => (
                <Card key={id} hover padding="lg" className="group cursor-pointer text-left" onClick={() => setWs(id)}>
                  <button type="button" className="flex w-full items-start gap-4 text-left" onClick={() => setWs(id)}>
                    <div className={`rounded-xl border border-overlay bg-overlay-subtle p-3 ${color} transition-transform group-hover:scale-105 group-hover:border-interactive/20 group-hover:shadow-elevation-2`}>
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
        ))}
      </div>
    </div>
  );
}
