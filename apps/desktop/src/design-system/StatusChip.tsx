import { cn } from "@/lib/utils";

const styles: Record<string, { bg: string; dot: string; pulse?: boolean }> = {
  connected: { bg: "bg-cx-success/12 text-cx-success border-cx-success/25", dot: "bg-cx-success" },
  healthy: { bg: "bg-cx-success/12 text-cx-success border-cx-success/25", dot: "bg-cx-success" },
  completed: { bg: "bg-cx-success/12 text-cx-success border-cx-success/25", dot: "bg-cx-success" },
  running: { bg: "bg-interactive-muted text-interactive border-interactive/30", dot: "bg-interactive", pulse: true },
  warning: { bg: "bg-cx-warning/12 text-cx-warning border-cx-warning/25", dot: "bg-cx-warning" },
  critical: { bg: "bg-cx-danger/12 text-cx-danger border-cx-danger/25", dot: "bg-cx-danger" },
  failed: { bg: "bg-cx-danger/12 text-cx-danger border-cx-danger/25", dot: "bg-cx-danger" },
  queued: { bg: "bg-cx-queued/12 text-cx-muted border-overlay-strong", dot: "bg-cx-muted" },
  scheduled: { bg: "bg-cx-muted/10 text-cx-muted border-overlay-strong", dot: "bg-cx-muted" },
  offline: { bg: "bg-cx-offline/12 text-cx-offline border-overlay-strong", dot: "bg-cx-offline" },
  disconnected: { bg: "bg-cx-offline/12 text-cx-offline border-overlay-strong", dot: "bg-cx-offline" },
  output: { bg: "bg-cx-accent/12 text-cx-accent border-cx-accent/25", dot: "bg-cx-accent" },
  unknown: { bg: "bg-overlay-subtle text-cx-muted border-overlay-strong", dot: "bg-cx-muted" },
};

interface StatusChipProps {
  status: string;
  label?: string;
  showDot?: boolean;
  size?: "sm" | "md";
}

export function StatusChip({ status, label, showDot = true, size = "sm" }: StatusChipProps) {
  const key = status.toLowerCase();
  const style = styles[key] ?? styles.unknown;

  return (
    <span
      className={cn(
        "inline-flex items-center gap-1.5 rounded-full border font-semibold uppercase tracking-wide",
        size === "sm" ? "px-2 py-0.5 text-[10px]" : "px-2.5 py-1 text-xs",
        style.bg,
      )}
    >
      {showDot && (
        <span
          className={cn(
            "rounded-full",
            size === "sm" ? "h-1.5 w-1.5" : "h-2 w-2",
            style.dot,
            style.pulse && "animate-pulse-soft",
          )}
        />
      )}
      {label ?? status}
    </span>
  );
}
