import { FileCode, Terminal } from "lucide-react";

import type { ViewerUsedByEntry } from "@/api/client";
import { cn } from "@/lib/utils";

interface UsedByPanelProps {
  title: string;
  emptyLabel: string;
  entries: ViewerUsedByEntry[];
  onOpenFile?: (path: string, name: string) => void;
  className?: string;
}

function entryIcon(kind: string) {
  if (kind === "jcl_job") return Terminal;
  return FileCode;
}

export function UsedByPanel({ title, emptyLabel, entries, onOpenFile, className }: UsedByPanelProps) {
  return (
    <section className={cn("rounded-xl border border-overlay bg-surface-card p-5", className)}>
      <div className="flex items-center justify-between gap-2">
        <h3 className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">{title}</h3>
        <span className="text-[10px] text-cx-muted">{entries.length}</span>
      </div>
      {entries.length ? (
        <ul className="mt-3 space-y-1">
          {entries.map((entry) => {
            const Icon = entryIcon(entry.kind);
            const canOpen = !!entry.path && !!onOpenFile;
            return (
              <li key={`${entry.kind}-${entry.name}-${entry.path ?? ""}`}>
                <button
                  type="button"
                  disabled={!canOpen}
                  onClick={() => {
                    if (entry.path && onOpenFile) onOpenFile(entry.path, entry.name);
                  }}
                  className={cn(
                    "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm",
                    canOpen
                      ? "text-cx-text hover:bg-overlay-hover"
                      : "cursor-default text-cx-muted",
                  )}
                >
                  <Icon size={14} className="shrink-0 opacity-70" />
                  <span className="min-w-0 flex-1 truncate font-mono">{entry.name}</span>
                  {entry.path && (
                    <span className="hidden max-w-[45%] truncate text-[10px] text-cx-muted sm:inline">
                      {entry.path}
                    </span>
                  )}
                </button>
              </li>
            );
          })}
        </ul>
      ) : (
        <p className="mt-3 text-sm text-cx-muted">{emptyLabel}</p>
      )}
    </section>
  );
}
