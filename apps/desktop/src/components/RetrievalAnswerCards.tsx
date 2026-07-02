import type { AnswerBlock } from "@/api/client";
import { cn } from "@/lib/utils";

interface RetrievalAnswerCardsProps {
  blocks: AnswerBlock[];
  header?: string;
  className?: string;
  onProgramClick?: (program: string) => void;
  onCitationClick?: (citation: string, program: string) => void;
}

function scoreBadge(score: number): string {
  return `${Math.round(score * 100)}%`;
}

export function RetrievalAnswerCards({
  blocks,
  header,
  className,
  onProgramClick,
  onCitationClick,
}: RetrievalAnswerCardsProps) {
  if (!blocks.length) return null;

  return (
    <div className={cn("space-y-3", className)}>
      {header && <p className="text-sm font-medium text-cx-text/90 whitespace-pre-wrap">{header}</p>}
      <div className="space-y-2.5">
        {blocks.map((block, index) => (
          <article
            key={`${block.program}-${index}`}
            className="rounded-xl border border-overlay bg-surface-card/80 px-3.5 py-3 shadow-elevation-1"
          >
            <div className="flex flex-wrap items-center gap-2 mb-2">
              <button
                type="button"
                onClick={() => onProgramClick?.(block.program)}
                className="font-mono text-sm font-semibold text-interactive hover:underline"
              >
                {block.program}
              </button>
              <span className="rounded-full border border-overlay-strong bg-overlay-subtle px-2 py-0.5 text-[10px] tabular-nums text-cx-muted">
                {scoreBadge(block.score)}
              </span>
              {block.purpose && (
                <span className="text-xs text-cx-muted truncate">{block.purpose}</span>
              )}
            </div>
            {block.evidences.length > 0 && (
              <ul className="space-y-1.5">
                {block.evidences.map((ev, evIndex) => (
                  <li key={evIndex} className="text-xs text-cx-text/80 leading-relaxed">
                    {ev.snippet && (
                      <span className="block mb-1 text-cx-muted/90">
                        {ev.snippet.length > 120 ? `${ev.snippet.slice(0, 120)}…` : ev.snippet}
                      </span>
                    )}
                    {ev.citation && (
                      <button
                        type="button"
                        onClick={() => onCitationClick?.(ev.citation, block.program)}
                        className="inline-flex items-center rounded-md border border-interactive/20 bg-interactive/5 px-2 py-0.5 font-mono text-[10px] text-interactive hover:bg-interactive/10"
                      >
                        {ev.citation}
                      </button>
                    )}
                  </li>
                ))}
              </ul>
            )}
          </article>
        ))}
      </div>
    </div>
  );
}
