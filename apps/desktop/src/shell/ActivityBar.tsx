import {
  Code2,
  GitBranch,
  Briefcase,
  Terminal,
  Search,
  Database,
  Sparkles,
  Settings,
  Activity,
  LayoutDashboard,
  Rocket,
  Plug,
  FolderTree,
  Target,
  BookOpen,
  Brain,
  ScrollText,
} from "lucide-react";

import { cn } from "@/lib/utils";
import type { WorkspaceId } from "@/stores/workspaceStore";
import { useWorkspaceStore } from "@/stores/workspaceStore";

const groups: { label?: string; items: { id: WorkspaceId; icon: typeof Code2; label: string }[] }[] = [
  {
    items: [{ id: "dashboard", icon: LayoutDashboard, label: "Dashboard" }],
  },
  {
    label: "Develop",
    items: [
      { id: "editor", icon: Code2, label: "Editor" },
      { id: "program", icon: FolderTree, label: "Program Explorer" },
      { id: "dependency", icon: GitBranch, label: "Dependency Graph" },
      { id: "search", icon: Search, label: "Search" },
    ],
  },
  {
    label: "Operations",
    items: [
      { id: "jobs", icon: Briefcase, label: "Job Explorer" },
      { id: "spool", icon: ScrollText, label: "Spool Viewer" },
      { id: "terminal", icon: Terminal, label: "Terminal" },
      { id: "dataset", icon: Database, label: "Datasets" },
      { id: "compile", icon: Rocket, label: "Compile" },
    ],
  },
  {
    label: "Intelligence",
    items: [
      { id: "investigation", icon: Sparkles, label: "AI Investigation" },
      { id: "execution-memory", icon: Brain, label: "Execution Memory" },
      { id: "entrypoints", icon: Target, label: "Entry Points" },
      { id: "knowledge", icon: BookOpen, label: "Knowledge Base" },
    ],
  },
  {
    label: "System",
    items: [
      { id: "connection", icon: Plug, label: "Connections" },
      { id: "settings", icon: Settings, label: "Settings" },
      { id: "diagnostics", icon: Activity, label: "Diagnostics" },
    ],
  },
];

export function ActivityBar() {
  const ws = useWorkspaceStore((s) => s.activeWorkspace);
  const setWs = useWorkspaceStore((s) => s.setActiveWorkspace);

  return (
    <aside className="relative flex w-14 shrink-0 flex-col items-center border-r border-overlay/80 bg-surface-panel/85 py-3 glass-panel backdrop-blur-xl">
      <div className="pointer-events-none absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-interactive/30 to-transparent" />
      <div className="flex flex-1 flex-col items-center gap-1 overflow-y-auto">
        {groups.map((group, gi) => (
          <div key={gi} className="flex w-full flex-col items-center">
            {group.label && gi > 0 && <div className="my-2 h-px w-7 bg-overlay-muted" />}
            {group.items.map(({ id, icon: Icon, label }) => {
              const active = ws === id;
              return (
                <button
                  key={id}
                  type="button"
                  title={label}
                  onClick={() => setWs(id)}
                  className={cn(
                    "group relative flex h-11 w-11 items-center justify-center rounded-xl transition-all duration-200",
                    active
                      ? "bg-interactive-muted text-interactive activity-bar-glow shadow-elevation-1"
                      : "text-cx-muted hover:bg-overlay-hover hover:text-cx-text",
                  )}
                >
                  {active && (
                    <span className="absolute left-0 top-1/2 h-6 w-[3px] -translate-y-1/2 rounded-r-full bg-gradient-to-b from-interactive to-cx-ai" />
                  )}
                  <Icon
                    size={18}
                    className={cn("transition-transform duration-200", !active && "group-hover:scale-110")}
                  />
                </button>
              );
            })}
          </div>
        ))}
      </div>
    </aside>
  );
}
