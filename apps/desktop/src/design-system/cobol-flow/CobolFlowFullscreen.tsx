import { createPortal } from "react-dom";
import { useEffect } from "react";

import { X } from "lucide-react";

import type { CobolFlowGraph } from "@/api/client";

import { CobolFlowEngine } from "./CobolFlowEngine";
import { CobolFlowToolbar } from "./CobolFlowToolbar";
import type { CobolFlowFilters } from "./types";

interface CobolFlowFullscreenProps {
  open: boolean;
  onClose: () => void;
  graph: CobolFlowGraph;
  filters: CobolFlowFilters;
  onNodeNavigate?: (line: number) => void;
  programName?: string;
}

export function CobolFlowFullscreen({
  open,
  onClose,
  graph,
  filters,
  onNodeNavigate,
  programName,
}: CobolFlowFullscreenProps) {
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
          <h2 className="text-sm font-semibold text-cx-text">COBOL Flow — {programName ?? "Program"}</h2>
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
      <div className="flex min-h-0 flex-1 flex-col">
        <CobolFlowEngine
          graph={graph}
          filters={filters}
          onNodeNavigate={(line) => {
            onNodeNavigate?.(line);
            onClose();
          }}
          showMinimap
          renderToolbar={({ resetLayout }) => (
            <CobolFlowToolbar graph={graph} programName={programName} onResetLayout={resetLayout} />
          )}
        />
      </div>
    </div>,
    document.body,
  );
}
