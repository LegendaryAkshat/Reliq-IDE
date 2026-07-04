import { cn } from "@/lib/utils";

import type { ReactNode } from "react";

interface AICardProps {
  title: string;
  children: ReactNode;
  confidence?: number;
  timestamp?: string;
  subtitle?: string;
  className?: string;
  actions?: ReactNode;
  tools?: string[];
}

function formatToolLabel(tool: string): string {
  return tool
    .split(/[-_]/)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1).toLowerCase())
    .join(" ");
}

export function AIConfidenceRing({ value = 85, size = 32 }: { value?: number; size?: number }) {
  const r = (size - 4) / 2;
  const circ = 2 * Math.PI * r;
  const offset = circ - (value / 100) * circ;

  return (
    <svg width={size} height={size} className="shrink-0 -rotate-90">
      <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--overlay-strong)" strokeWidth={2} />
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke="var(--color-interactive)"
        strokeWidth={2}
        strokeDasharray={circ}
        strokeDashoffset={offset}
        strokeLinecap="round"
        className="transition-all duration-700"
      />
    </svg>
  );
}

export function AICard({ title, children, confidence, timestamp, subtitle, className, actions, tools }: AICardProps) {
  const showFooter = Boolean(timestamp || tools?.length);
  const content =
    typeof children === "string" || typeof children === "number" ? (
      <p className="break-words">{children}</p>
    ) : (
      children
    );

  return (
    <div
      className={cn(
        "ai-card group relative shrink-0 overflow-visible rounded-xl border border-overlay bg-surface-card shadow-elevation-2 transition-all duration-300 hover:border-interactive/25 hover:shadow-elevation-3",
        className,
      )}
    >
      <div className="pointer-events-none absolute inset-0 overflow-hidden rounded-xl">
        <div className="absolute -bottom-8 -right-8 h-32 w-32 rounded-full bg-interactive/[0.04] blur-2xl" />
        <div className="absolute inset-0 bg-gradient-to-b from-[var(--overlay-subtle)] to-transparent" />
      </div>

      <div className="ai-card-glow absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-interactive/40 to-transparent" />

      <div className="relative flex items-center justify-between gap-2 border-b border-overlay px-4 py-3">
        <div className="flex items-center gap-2.5 min-w-0">
          <span className="h-4 w-0.5 shrink-0 rounded-full bg-interactive/60" aria-hidden />
          <span className="truncate text-[11px] font-semibold uppercase tracking-wider text-cx-text">{title}</span>
        </div>
        <div className="flex shrink-0 items-center gap-2">
          {confidence != null && (
            <div className="flex items-center gap-1 rounded-full border border-overlay-strong bg-overlay-subtle px-1.5 py-0.5">
              <AIConfidenceRing value={confidence} size={18} />
              <span className="text-[10px] font-medium tabular-nums text-cx-muted">{confidence}%</span>
            </div>
          )}
          {actions}
        </div>
      </div>

      <div className="relative overflow-visible break-words px-4 py-3.5 text-sm leading-relaxed text-cx-text/90">
        {subtitle && <p className="mb-2 text-[11px] text-cx-muted">{subtitle}</p>}
        {content}
      </div>

      {showFooter && (
        <div className="relative flex flex-wrap items-center gap-2 border-t border-overlay px-4 py-2.5">
          {tools?.map((t) => (
            <span
              key={t}
              className="rounded-md border border-overlay bg-overlay-subtle px-2 py-0.5 text-[10px] font-medium tracking-wide text-cx-muted"
            >
              {formatToolLabel(t)}
            </span>
          ))}
          {timestamp && (
            <span className="ml-auto text-[10px] text-cx-muted">Generated {timestamp}</span>
          )}
        </div>
      )}
    </div>
  );
}
