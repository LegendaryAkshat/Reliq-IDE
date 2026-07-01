import { createPortal } from "react-dom";
import { useEffect } from "react";

import { X } from "lucide-react";

import type { JclFlowGraph } from "@/api/client";

import { JclFlowEngine } from "./JclFlowEngine";
import type { JclFlowFilters } from "./types";

interface JclFlowFullscreenProps {
  open: boolean;
  onClose: () => void;
  graph: JclFlowGraph;
  filters: JclFlowFilters;
  jobName?: string;
  onNodeNavigate?: (line: number) => void;
  onOpenRelated?: (externalKey: string, label?: string) => void;
}

export function JclFlowFullscreen({
  open,
  onClose,
  graph,
  filters,
  jobName,
  onNodeNavigate,
  onOpenRelated,
}: JclFlowFullscreenProps) {
  useEffect(() => {
    if (!open) return;
    const prev = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => {
      document.body.style.overflow = prev;
      window.removeEventListener("keydown", onKey);
    };
  }, [open, onClose]);

  if (!open) return null;

  return createPortal(
    <div className="fixed inset-0 z-[100] flex flex-col bg-surface-workspace">
      <div className="flex items-center justify-between border-b border-overlay bg-surface-raised/80 px-4 py-2 backdrop-blur-sm">
        <div>
          <h2 className="font-mono text-sm font-semibold text-cx-text">{jobName ?? "JCL Analysis"}</h2>
          <p className="text-[10px] text-cx-muted">Press Escape to close · Click a node to jump to source</p>
        </div>
        <button
          type="button"
          onClick={onClose}
          className="flex items-center gap-1.5 rounded-lg border border-overlay-strong bg-overlay-subtle px-3 py-1.5 text-xs text-cx-text hover:bg-overlay-muted"
        >
          <X size={14} />
          Close
        </button>
      </div>
      <div className="min-h-0 flex-1">
        <JclFlowEngine
          graph={graph}
          filters={filters}
          onNodeNavigate={onNodeNavigate}
          onOpenRelated={onOpenRelated}
          showMinimap
          showLegend
        />
      </div>
    </div>,
    document.body,
  );
}
