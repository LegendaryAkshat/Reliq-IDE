import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Search } from "lucide-react";

import { cn } from "@/lib/utils";
import { useGraphStore } from "@/stores/graphStore";

import type { GraphPayload } from "../utils/graphTransform";

interface GraphSearchProps {
  data?: GraphPayload;
  onSelectNode: (nodeId: string, kind: string, name: string) => void;
  className?: string;
}

export function GraphSearch({ data, onSelectNode, className }: GraphSearchProps) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [activeIdx, setActiveIdx] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const setSearchQuery = useGraphStore((s) => s.setSearchQuery);
  const setFlashNodeId = useGraphStore((s) => s.setFlashNodeId);

  const results = useMemo(() => {
    if (!query.trim() || !data?.nodes) return [];
    const q = query.toLowerCase();
    return data.nodes
      .filter((n) => n.name.toLowerCase().includes(q) || n.kind.toLowerCase().includes(q))
      .slice(0, 12);
  }, [query, data]);

  useEffect(() => {
    setSearchQuery(query);
  }, [query, setSearchQuery]);

  const selectResult = useCallback(
    (idx: number) => {
      const node = results[idx];
      if (!node) return;
      setFlashNodeId(node.id);
      onSelectNode(node.id, node.kind, node.name);
      setOpen(false);
      setQuery("");
    },
    [results, onSelectNode, setFlashNodeId],
  );

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setActiveIdx((i) => Math.min(i + 1, results.length - 1));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setActiveIdx((i) => Math.max(i - 1, 0));
    } else if (e.key === "Enter" && results.length) {
      e.preventDefault();
      selectResult(activeIdx);
    } else if (e.key === "Escape") {
      setOpen(false);
    }
  };

  return (
    <div className={cn("relative", className)}>
      <div className="flex items-center gap-2 rounded-xl border border-overlay-strong bg-overlay-subtle px-3 py-1.5">
        <Search size={14} className="shrink-0 text-cx-muted" />
        <input
          ref={inputRef}
          value={query}
          onChange={(e) => {
            setQuery(e.target.value);
            setActiveIdx(0);
            setOpen(true);
          }}
          onFocus={() => setOpen(true)}
          onKeyDown={onKeyDown}
          placeholder="Search graph…"
          className="w-36 bg-transparent text-xs text-cx-text outline-none placeholder:text-cx-muted/70 lg:w-48"
        />
      </div>
      {open && results.length > 0 && (
        <ul className="absolute left-0 top-full z-50 mt-1 max-h-64 w-full min-w-[220px] overflow-auto rounded-xl border border-overlay-strong bg-surface-card/98 py-1 shadow-elevation-3 backdrop-blur-xl">
          {results.map((n, i) => (
            <li key={n.id}>
              <button
                type="button"
                className={cn(
                  "flex w-full flex-col px-3 py-2 text-left transition-colors",
                  i === activeIdx ? "bg-overlay-muted text-cx-text" : "hover:bg-overlay-subtle",
                )}
                onMouseEnter={() => setActiveIdx(i)}
                onClick={() => selectResult(i)}
              >
                <span className="truncate font-mono text-xs">{n.name}</span>
                <span className="text-[10px] uppercase text-cx-muted">{n.kind}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
