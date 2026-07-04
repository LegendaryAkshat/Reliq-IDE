import { StatusChip } from "./StatusChip";

export function StatusBadge({ status, label }: { status: string; label?: string; animated?: boolean }) {
  return <StatusChip status={status} label={label} />;
}

export function ProgressRing({ value, size = 28 }: { value: number; size?: number }) {
  const r = (size - 3) / 2;
  const circ = 2 * Math.PI * r;
  const offset = circ - (Math.min(100, Math.max(0, value)) / 100) * circ;
  const color = value >= 100 ? "var(--cx-success)" : "var(--color-interactive)";

  return (
    <svg width={size} height={size} className="shrink-0 -rotate-90">
      <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--overlay-strong)" strokeWidth={2} />
      <circle
        cx={size / 2}
        cy={size / 2}
        r={r}
        fill="none"
        stroke={color}
        strokeWidth={2}
        strokeDasharray={circ}
        strokeDashoffset={offset}
        strokeLinecap="round"
      />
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
