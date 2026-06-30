import { cn } from "@/lib/utils";

import { StatusChip } from "./StatusChip";



const legacyStyles: Record<string, string> = {

  healthy: "bg-cx-success/15 text-cx-success border-cx-success/30",

  warning: "bg-cx-warning/15 text-cx-warning border-cx-warning/30",

  critical: "bg-cx-danger/15 text-cx-danger border-cx-danger/30",

  running: "bg-interactive-muted text-interactive border-interactive/30 animate-pulse-soft",

  queued: "bg-cx-muted/15 text-cx-muted border-overlay-strong",

  completed: "bg-cx-success/15 text-cx-success border-cx-success/30",

  failed: "bg-cx-danger/15 text-cx-danger border-cx-danger/30",

  output: "bg-cx-accent/15 text-cx-accent border-cx-accent/30",

  scheduled: "bg-cx-muted/15 text-cx-muted border-overlay-strong",

  unknown: "bg-cx-muted/10 text-cx-muted border-overlay-strong",

};



export function StatusBadge({ status, label, animated = true }: { status: string; label?: string; animated?: boolean }) {

  if (animated) {

    return <StatusChip status={status} label={label} />;

  }

  const key = status.toLowerCase();

  return (

    <span className={cn("inline-flex items-center rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide border", legacyStyles[key] ?? legacyStyles.unknown)}>

      {label ?? status}

    </span>

  );

}



export function ProgressRing({ value, size = 28 }: { value: number; size?: number }) {

  const r = (size - 3) / 2;

  const circ = 2 * Math.PI * r;

  const offset = circ - (Math.min(100, Math.max(0, value)) / 100) * circ;

  const color = value >= 100 ? "var(--cx-success)" : "var(--color-interactive)";

  return (

    <svg width={size} height={size} className="shrink-0 -rotate-90">

      <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--overlay-strong)" strokeWidth={2} />

      <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke={color} strokeWidth={2} strokeDasharray={circ} strokeDashoffset={offset} strokeLinecap="round" />

    </svg>

  );

}



export function MetricPill({ label, value }: { label: string; value: string | number }) {

  return (

    <div className="rounded-xl border border-overlay bg-surface-card px-3 py-2.5 shadow-elevation-1 transition-colors hover:border-overlay-strong">

      <div className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">{label}</div>

      <div className="mt-0.5 text-lg font-semibold tracking-tight text-cx-text">{value}</div>

    </div>

  );

}


