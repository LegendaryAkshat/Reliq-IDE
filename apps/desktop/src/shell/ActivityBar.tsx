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

} from "lucide-react";

import { ReliqLogo } from "@reliq/icons";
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

      { id: "terminal", icon: Terminal, label: "Terminal" },

      { id: "dataset", icon: Database, label: "Datasets" },

      { id: "compile", icon: Rocket, label: "Compile" },

    ],

  },

  {

    label: "Intelligence",

    items: [
      { id: "investigation", icon: Sparkles, label: "AI Investigation" },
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

    <aside className="flex w-[52px] shrink-0 flex-col items-center border-r border-white/[0.06] bg-surface-panel py-3 glass-panel">

      <div className="mb-4 flex h-9 w-9 items-center justify-center rounded-xl bg-white/[0.06] ring-1 ring-white/10">

        <ReliqLogo size={20} />

      </div>

      <div className="flex flex-1 flex-col items-center gap-1 overflow-y-auto">

        {groups.map((group, gi) => (

          <div key={gi} className="flex w-full flex-col items-center">

            {group.label && gi > 0 && (

              <div className="my-1.5 h-px w-6 bg-white/[0.06]" />

            )}

            {group.items.map(({ id, icon: Icon, label }) => {

              const active = ws === id;

              return (

                <button

                  key={id}

                  type="button"

                  title={label}

                  onClick={() => setWs(id)}

                  className={cn(

                    "group relative flex h-10 w-10 items-center justify-center rounded-lg transition-all duration-150",

                    active
                      ? "bg-white/[0.08] text-cx-text"
                      : "text-cx-muted hover:bg-white/[0.05] hover:text-cx-text",

                  )}

                >

                  {active && (

                    <span className="absolute left-0 top-1/2 h-5 w-[3px] -translate-y-1/2 rounded-r-full bg-white/50" />

                  )}

                  <Icon size={18} className={cn("transition-transform duration-150", !active && "group-hover:scale-110")} />

                </button>

              );

            })}

          </div>

        ))}

      </div>

    </aside>

  );

}


