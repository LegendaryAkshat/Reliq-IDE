import { useEffect, useState } from "react";

import { useQuery } from "@tanstack/react-query";
import { X } from "lucide-react";

import { api } from "@/api/client";
import { ProgramNavigator } from "@/components/ProgramNavigator";
import { Button } from "@/design-system/Button";

export interface ChangeProgramDialogProps {
  open: boolean;
  onClose: () => void;
  projectId: string;
  currentName?: string;
  currentKind?: string;
  onSelect: (item: { kind: string; name: string }) => void;
}

export function ChangeProgramDialog({
  open,
  onClose,
  projectId,
  currentName,
  currentKind,
  onSelect,
}: ChangeProgramDialogProps) {
  const [search, setSearch] = useState("");

  const { data: tree, isLoading } = useQuery({
    queryKey: ["tree", projectId],
    queryFn: () => api.tree(projectId),
    enabled: !!projectId && open,
  });

  useEffect(() => {
    if (!open) setSearch("");
  }, [open]);

  useEffect(() => {
    if (!open) return;
    function onKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") onClose();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-modal-scrim p-4 backdrop-blur-sm"
      onClick={onClose}
      role="presentation"
    >
      <div
        className="flex h-[min(640px,85vh)] w-full max-w-lg flex-col overflow-hidden rounded-2xl border border-overlay-strong bg-surface-card shadow-elevation-4 animate-slide-up"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-labelledby="change-program-title"
      >
        <div className="flex shrink-0 items-center justify-between border-b border-overlay px-4 py-3">
          <div>
            <h2 id="change-program-title" className="text-sm font-semibold text-cx-text">
              Change program
            </h2>
            <p className="text-xs text-cx-muted">Select a COBOL program or JCL job to center the graph.</p>
          </div>
          <Button variant="ghost" size="sm" onClick={onClose} aria-label="Close">
            <X size={16} />
          </Button>
        </div>

        <div className="min-h-0 flex-1">
          <ProgramNavigator
            embedded
            groups={tree?.groups}
            isLoading={isLoading}
            search={search}
            onSearchChange={setSearch}
            activeName={currentName}
            activeKind={currentKind}
            onSelect={(item) => {
              onSelect({ kind: item.kind, name: item.name });
              onClose();
            }}
          />
        </div>
      </div>
    </div>
  );
}
