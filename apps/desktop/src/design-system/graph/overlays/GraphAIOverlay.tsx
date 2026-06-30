import { useState } from "react";
import { Sparkles, Route, AlertTriangle, FileSearch } from "lucide-react";

import { cn } from "@/lib/utils";

/**
 * Phase 3 — AI intelligence overlays for the dependency graph.
 * Wired to Investigation streaming API in future iteration.
 */
export type GraphAIMode = "none" | "business-flow" | "technical-flow" | "impact" | "risk" | "summary";

interface GraphAIOverlayProps {
  mode: GraphAIMode;
  onModeChange: (mode: GraphAIMode) => void;
  onExplain?: () => void;
  className?: string;
}

const MODES: { id: GraphAIMode; label: string; icon: typeof Sparkles }[] = [
  { id: "business-flow", label: "Business Flow", icon: Route },
  { id: "technical-flow", label: "Technical Flow", icon: FileSearch },
  { id: "impact", label: "Impact", icon: AlertTriangle },
  { id: "risk", label: "Risk", icon: AlertTriangle },
  { id: "summary", label: "AI Summary", icon: Sparkles },
];

export function GraphAIOverlay({ mode, onModeChange, onExplain, className }: GraphAIOverlayProps) {
  const [open, setOpen] = useState(false);

  return (
    <div className={cn("absolute bottom-4 left-4 z-20", className)}>
      <button
        type="button"
        onClick={() => setOpen(!open)}
        className="glass-panel flex items-center gap-2 rounded-xl px-3 py-2 text-xs text-interactive shadow-elevation-2"
      >
        <Sparkles size={14} />
        AI Overlays
      </button>
      {open && (
        <div className="mt-2 w-48 rounded-xl border border-overlay-strong bg-surface-card/95 p-2 shadow-elevation-3 backdrop-blur-xl">
          {MODES.map(({ id, label, icon: Icon }) => (
            <button
              key={id}
              type="button"
              onClick={() => onModeChange(id)}
              className={cn(
                "flex w-full items-center gap-2 rounded-lg px-2 py-1.5 text-left text-[10px]",
                mode === id ? "bg-interactive-muted text-interactive" : "text-cx-muted hover:bg-overlay-subtle",
              )}
            >
              <Icon size={12} />
              {label}
            </button>
          ))}
          <button
            type="button"
            onClick={onExplain}
            className="mt-1 w-full rounded-lg border border-interactive/20 px-2 py-1.5 text-[10px] text-interactive hover:bg-interactive-muted"
          >
            Explain selected node
          </button>
        </div>
      )}
    </div>
  );
}
