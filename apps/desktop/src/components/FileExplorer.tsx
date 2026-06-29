import { useQuery } from "@tanstack/react-query";
import { ChevronRight, FileCode2, Loader2 } from "lucide-react";
import { useState } from "react";
import { api } from "@/api/client";
import { cn } from "@/lib/utils";
import { useWorkspaceStore } from "@/stores/workspaceStore";

export function FileExplorer() {
  const projectId = useWorkspaceStore((s) => s.projectId)!;
  const openFile = useWorkspaceStore((s) => s.openFile);
  const activeTabPath = useWorkspaceStore((s) => s.activeTabPath);
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});

  const { data, isLoading } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId,
  });

  if (isLoading) {
    return (
      <div className="flex items-center gap-2 p-4 text-cx-muted text-sm">
        <Loader2 className="animate-spin" size={16} /> Indexing…
      </div>
    );
  }

  return (
    <div className="h-full overflow-auto p-2 text-sm animate-fade-in">
      <p className="mb-2 px-2 text-xs font-semibold uppercase tracking-wider text-cx-muted">Files</p>
      {data?.groups.map((group) => {
        const isOpen = expanded[group.ext] !== false;
        return (
          <div key={group.ext} className="mb-1">
            <button
              type="button"
              className="flex w-full items-center gap-1 rounded-md px-2 py-1.5 text-left hover:bg-cx-raised"
              onClick={() => setExpanded((e) => ({ ...e, [group.ext]: !isOpen }))}
            >
              <ChevronRight size={14} className={cn("transition-transform", isOpen && "rotate-90")} />
              <span className="font-medium text-cx-text">{group.label}</span>
              <span className="ml-auto text-xs text-cx-muted">{group.files.length}</span>
            </button>
            {isOpen && (
              <ul className="ml-3 border-l border-cx-border pl-2">
                {group.files.map((f) => (
                  <li key={f.path}>
                    <button
                      type="button"
                      className={cn(
                        "flex w-full items-center gap-2 rounded-md px-2 py-1 text-left hover:bg-cx-accent/10",
                        activeTabPath === f.path && "bg-cx-accent/15 text-cx-accent",
                      )}
                      onClick={() =>
                        openFile({ path: f.path, name: f.name, ext: group.ext })
                      }
                    >
                      <FileCode2 size={14} className="shrink-0 opacity-70" />
                      <span className="truncate">{f.name}</span>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </div>
        );
      })}
    </div>
  );
}
