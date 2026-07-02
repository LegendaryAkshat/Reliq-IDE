import { FileText, Link2 } from "lucide-react";

import type { ViewerResponse, ViewerUsedByEntry } from "@/api/client";
import { Button } from "@/design-system/Button";
import { EmptyState } from "@/design-system/EmptyState";
import { FlowSummaryBanner } from "@/design-system/graph/shared";
import { UsedByPanel } from "@/components/UsedByPanel";

interface OutlineSymbol {
  kind: string;
  name: string;
  line: number;
}

interface CopybookAnalysisViewProps {
  viewerData: ViewerResponse;
  copybookName?: string;
  outlineSymbols?: OutlineSymbol[];
  usedBy?: ViewerUsedByEntry[];
  onNavigateToLine: (line: number) => void;
  onOpenFile?: (path: string, name: string) => void;
  onRebuild: () => void;
}

export function CopybookAnalysisView({
  viewerData,
  copybookName,
  outlineSymbols = [],
  usedBy = [],
  onNavigateToLine,
  onOpenFile,
  onRebuild,
}: CopybookAnalysisViewProps) {
  const divInfo = (viewerData.graph as { divInfo?: Record<string, unknown> } | null | undefined)?.divInfo;
  const ident = divInfo?.identification as { program_id?: string; type?: string; copies?: { name: string }[] } | undefined;
  const copies = ident?.copies ?? [];
  const name = copybookName ?? ident?.program_id ?? "Copybook";

  const divisions = outlineSymbols.filter((s) => s.kind === "division");
  const sections = outlineSymbols.filter((s) => s.kind === "section");
  const paragraphs = outlineSymbols.filter((s) => s.kind === "paragraph");

  return (
    <div className="flex h-full flex-col overflow-hidden bg-surface-workspace">
      <FlowSummaryBanner summaryHtml={viewerData.summary_html} />
      <div className="flex-1 overflow-auto p-6">
        <div className="mx-auto max-w-3xl space-y-6">
          <header className="rounded-xl border border-overlay bg-surface-card p-5">
            <div className="flex items-start gap-3">
              <FileText size={20} className="mt-0.5 shrink-0 text-interactive" />
              <div>
                <p className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">Copybook Analysis</p>
                <h2 className="mt-1 font-mono text-lg text-cx-text">{name}</h2>
                <p className="mt-2 text-sm text-cx-muted">
                  Dependency and structure view for this copybook member. Copybooks are declaration-only members and do not have procedure flow graphs.
                </p>
              </div>
            </div>
          </header>

          <UsedByPanel
            title="Used by programs"
            emptyLabel="No programs reference this copybook in the indexed codebase. Re-index the project if files were added recently."
            entries={usedBy}
            onOpenFile={onOpenFile}
          />

          <section className="rounded-xl border border-overlay bg-surface-card p-5">
            <h3 className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">Nested COPY statements</h3>
            {copies.length ? (
              <ul className="mt-3 space-y-1">
                {copies.map((copy) => (
                  <li key={copy.name}>
                    <button
                      type="button"
                      onClick={() => {
                        const match = outlineSymbols.find((s) => s.name.toUpperCase().includes(copy.name.toUpperCase()));
                        if (match) onNavigateToLine(match.line);
                      }}
                      className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm text-cx-text hover:bg-overlay-hover"
                    >
                      <Link2 size={14} className="shrink-0 text-cx-muted" />
                      <span className="font-mono">{copy.name}</span>
                    </button>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="mt-3 text-sm text-cx-muted">No nested COPY dependencies detected.</p>
            )}
          </section>

          {(divisions.length > 0 || sections.length > 0 || paragraphs.length > 0) && (
            <section className="rounded-xl border border-overlay bg-surface-card p-5">
              <h3 className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">Structure</h3>
              <div className="mt-3 space-y-3">
                {divisions.length > 0 && (
                  <SymbolGroup title="Divisions" symbols={divisions} onNavigateToLine={onNavigateToLine} />
                )}
                {sections.length > 0 && (
                  <SymbolGroup title="Sections" symbols={sections} onNavigateToLine={onNavigateToLine} />
                )}
                {paragraphs.length > 0 && (
                  <SymbolGroup title="Paragraphs" symbols={paragraphs} onNavigateToLine={onNavigateToLine} />
                )}
              </div>
            </section>
          )}

          {!copies.length && !outlineSymbols.length && !viewerData.summary_html && !usedBy.length && (
            <EmptyState
              title="No copybook analysis available"
              description="Try rebuilding the analysis index or re-opening the file."
              actions={
                <Button variant="secondary" size="sm" onClick={onRebuild}>
                  Rebuild analysis
                </Button>
              }
            />
          )}
        </div>
      </div>
    </div>
  );
}

function SymbolGroup({
  title,
  symbols,
  onNavigateToLine,
}: {
  title: string;
  symbols: OutlineSymbol[];
  onNavigateToLine: (line: number) => void;
}) {
  return (
    <div>
      <p className="mb-1.5 text-xs font-medium text-cx-muted">{title}</p>
      <ul className="space-y-0.5">
        {symbols.map((s) => (
          <li key={`${s.kind}-${s.line}-${s.name}`}>
            <button
              type="button"
              onClick={() => onNavigateToLine(s.line)}
              className="flex w-full items-center justify-between gap-2 rounded-md px-2 py-1 text-left text-xs hover:bg-overlay-hover"
            >
              <span className="truncate font-mono text-cx-text">{s.name}</span>
              <span className="shrink-0 text-cx-muted">L{s.line}</span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
