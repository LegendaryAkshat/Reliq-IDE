import { cn } from "@/lib/utils";

import type { CobolFlowFilters } from "./types";

interface CobolFlowSidebarProps {
  filters: CobolFlowFilters;
  onChange: (filters: CobolFlowFilters) => void;
  divInfo?: Record<string, unknown>;
  className?: string;
}

function FilterSection({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="border-b border-overlay py-3">
      <div className="mb-2 text-[10px] font-semibold uppercase tracking-wider text-cx-muted">{title}</div>
      <div className="space-y-1">{children}</div>
    </div>
  );
}

function FilterCheckbox({
  id,
  label,
  checked,
  onChange,
}: {
  id: string;
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <label htmlFor={id} className="flex cursor-pointer items-center gap-2 rounded px-1 py-0.5 text-xs text-cx-text hover:bg-overlay-subtle">
      <input
        id={id}
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="rounded border-overlay-strong bg-overlay-subtle accent-interactive"
      />
      {label}
    </label>
  );
}

export function CobolFlowSidebar({ filters, onChange, divInfo, className }: CobolFlowSidebarProps) {
  const set = (patch: Partial<CobolFlowFilters>) => onChange({ ...filters, ...patch });

  const ident = divInfo?.identification as { program_id?: string; type?: string } | undefined;

  return (
    <aside className={cn("flex h-full w-52 shrink-0 flex-col overflow-auto border-r border-overlay bg-surface-panel/80 p-3", className)}>
      <FilterSection title="Resources">
        <FilterCheckbox id="cb-copy" label="Copybooks" checked={filters.showCopy} onChange={(v) => set({ showCopy: v })} />
        <FilterCheckbox id="cb-file" label="Files" checked={filters.showFile} onChange={(v) => set({ showFile: v })} />
        <FilterCheckbox id="cb-db2" label="DB2 Tables" checked={filters.showDb2} onChange={(v) => set({ showDb2: v })} />
        <FilterCheckbox id="cb-cics" label="CICS" checked={filters.showCics} onChange={(v) => set({ showCics: v })} />
        <FilterCheckbox id="cb-called" label="Called Programs" checked={filters.showCalled} onChange={(v) => set({ showCalled: v })} />
      </FilterSection>

      <FilterSection title="Flow Edges">
        <FilterCheckbox id="cb-flow" label="Sequential flow" checked={filters.showFlow} onChange={(v) => set({ showFlow: v })} />
        <FilterCheckbox id="cb-perform" label="PERFORM arrows" checked={filters.showPerform} onChange={(v) => set({ showPerform: v })} />
        <FilterCheckbox id="cb-goto" label="GO TO arrows" checked={filters.showGoto} onChange={(v) => set({ showGoto: v })} />
        <FilterCheckbox id="cb-res-edges" label="Resource connections" checked={filters.showResEdges} onChange={(v) => set({ showResEdges: v })} />
        <FilterCheckbox id="cb-copy-edges" label="Copybook connections" checked={filters.showCopyEdges} onChange={(v) => set({ showCopyEdges: v })} />
      </FilterSection>

      <FilterSection title="Display">
        <FilterCheckbox id="cb-sec-labels" label="Section labels" checked={filters.showSectionLabels} onChange={(v) => set({ showSectionLabels: v })} />
      </FilterSection>

      {ident?.program_id && (
        <div className="mt-2 rounded-lg border border-overlay bg-overlay-subtle p-2 text-xs">
          <div className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">Identification</div>
          <div className="mt-1 font-mono text-cx-text">{ident.program_id}</div>
          {ident.type && (
            <span className="mt-1 inline-block rounded border border-interactive/30 bg-interactive-muted px-1.5 py-0.5 text-[9px] font-semibold uppercase text-interactive">
              {ident.type}
            </span>
          )}
        </div>
      )}
    </aside>
  );
}
