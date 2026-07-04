import { useEffect, useState } from "react";

import { useQuery } from "@tanstack/react-query";

import { api } from "@/api/client";

import { useWorkspaceStore, type WorkspaceId } from "@/stores/workspaceStore";

import { Search, Command } from "lucide-react";

import { cn } from "@/lib/utils";



const WORKSPACE_COMMANDS: { id: WorkspaceId; label: string }[] = [

  { id: "dashboard", label: "Workspace Dashboard" },

  { id: "editor", label: "Code Editor" },

  { id: "program", label: "Program Explorer" },

  { id: "dependency", label: "Dependency Graph" },

  { id: "jobs", label: "Job Explorer" },

  { id: "spool", label: "Spool Viewer" },

  { id: "terminal", label: "TN3270 Terminal" },

  { id: "dataset", label: "Dataset Explorer" },

  { id: "investigation", label: "AI Investigation" },
  { id: "execution-memory", label: "Execution Memory" },
  { id: "entrypoints", label: "Entry Points" },
  { id: "knowledge", label: "Knowledge Base" },
  { id: "search", label: "Global Search" },

  { id: "compile", label: "Compile Wizard" },

  { id: "connection", label: "Connection Manager" },

  { id: "settings", label: "Settings" },

  { id: "diagnostics", label: "Diagnostics" },

];



export function CommandPalette() {

  const open = useWorkspaceStore((s) => s.commandPaletteOpen);

  const setOpen = useWorkspaceStore((s) => s.setCommandPaletteOpen);

  const projectId = useWorkspaceStore((s) => s.projectId);

  const openFile = useWorkspaceStore((s) => s.openFile);

  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);

  const [query, setQuery] = useState("");

  const [selectedIndex, setSelectedIndex] = useState(0);



  const { data: tree } = useQuery({

    queryKey: ["tree", projectId],

    queryFn: () => api.tree(projectId!),

    enabled: !!projectId && open,

  });



  useEffect(() => {

    if (!open) { setQuery(""); setSelectedIndex(0); }

  }, [open]);



  if (!open) return null;



  const allFiles =

    tree?.groups.flatMap((g) => g.files.map((f) => ({ ...f, ext: g.ext, label: g.label }))) ?? [];

  const q = query.toLowerCase();

  const filtered = q

    ? allFiles.filter((f) => f.name.toLowerCase().includes(q) || f.path.toLowerCase().includes(q)).slice(0, 15)

    : allFiles.slice(0, 10);



  const actions = WORKSPACE_COMMANDS.filter((a) => !q || a.label.toLowerCase().includes(q));

  const allItems = [

    ...actions.map((a) => ({ type: "workspace" as const, ...a })),

    ...filtered.map((f) => ({ type: "file" as const, ...f })),

  ];



  function handleSelect(index: number) {

    const item = allItems[index];

    if (!item) return;

    if (item.type === "workspace") {

      setActiveWorkspace(item.id);

    } else {

      openFile({ path: item.path, name: item.name, ext: item.ext });

    }

    setOpen(false);

  }



  return (

    <div

      className="fixed inset-0 z-50 flex items-start justify-center bg-modal-scrim pt-[10vh] animate-fade-in backdrop-blur-md"

      onClick={() => setOpen(false)}

      role="presentation"

    >

      <div

        className="w-full max-w-2xl overflow-hidden rounded-2xl border border-interactive/20 bg-surface-card/95 shadow-elevation-4 backdrop-blur-xl animate-slide-up before:pointer-events-none before:absolute before:inset-x-0 before:top-0 before:h-px before:bg-gradient-to-r before:from-transparent before:via-interactive/40 before:to-transparent relative"

        onClick={(e) => e.stopPropagation()}

        role="dialog"

      >

        <div className="flex items-center gap-3 border-b border-overlay px-4">

          <Search size={18} className="shrink-0 text-cx-muted" />

          <input

            autoFocus

            value={query}

            onChange={(e) => { setQuery(e.target.value); setSelectedIndex(0); }}

            onKeyDown={(e) => {

              if (e.key === "ArrowDown") { e.preventDefault(); setSelectedIndex((i) => Math.min(i + 1, allItems.length - 1)); }

              if (e.key === "ArrowUp") { e.preventDefault(); setSelectedIndex((i) => Math.max(i - 1, 0)); }

              if (e.key === "Enter") handleSelect(selectedIndex);

            }}

            placeholder="Search files, workspaces, commands…"

            className="flex-1 bg-transparent py-4 text-sm text-cx-text outline-none placeholder:text-cx-muted/60"

          />

          <kbd className="hidden rounded-md border border-overlay-strong bg-overlay-subtle px-2 py-0.5 text-[10px] text-cx-muted sm:inline-flex items-center gap-1">

            <Command size={10} />K

          </kbd>

        </div>

        <ul className="max-h-[420px] overflow-auto py-2">

          {allItems.length === 0 && (

            <li className="px-4 py-8 text-center text-sm text-cx-muted">No results found</li>

          )}

          {allItems.map((item, i) => (

            <li key={item.type === "workspace" ? item.id : item.path}>

              <button

                type="button"

                className={cn(

                  "flex w-full items-center gap-3 px-4 py-2.5 text-left text-sm transition-colors",

                  i === selectedIndex ? "bg-overlay-muted text-cx-text" : "text-cx-muted hover:bg-overlay-subtle",

                )}

                onClick={() => handleSelect(i)}

                onMouseEnter={() => setSelectedIndex(i)}

              >

                <span className={cn(

                  "shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase",

                  item.type === "workspace" ? "bg-overlay-muted text-cx-text" : "bg-overlay-subtle text-cx-muted",

                )}>

                  {item.type === "workspace" ? "Workspace" : (item as typeof filtered[0]).label}

                </span>

                <span className="truncate">

                  {item.type === "workspace" ? item.label : (item as typeof filtered[0]).name}

                </span>

              </button>

            </li>

          ))}

        </ul>

      </div>

    </div>

  );

}


