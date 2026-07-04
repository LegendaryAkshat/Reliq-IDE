import { cn } from "@/lib/utils";
import type { ReactNode } from "react";
import { TrendingDown, TrendingUp, Minus } from "lucide-react";

interface MetricCardProps {
  label: string;
  value: string | number;
  trend?: "up" | "down" | "neutral";
  trendLabel?: string;
  icon?: ReactNode;
  className?: string;
}

export function MetricCard({ label, value, trend, trendLabel, icon, className }: MetricCardProps) {
  const TrendIcon = trend === "up" ? TrendingUp : trend === "down" ? TrendingDown : Minus;
  const trendColor = trend === "up" ? "text-cx-success" : trend === "down" ? "text-cx-danger" : "text-cx-muted";
  const valueStr = String(value);
  const isNumeric = /^-?\d+(\.\d+)?$/.test(valueStr.trim());

  return (
    <div
      className={cn(
        "group relative min-w-0 overflow-hidden rounded-xl border border-overlay bg-surface-card p-4 shadow-elevation-2 transition-all duration-300",
        "before:pointer-events-none before:absolute before:inset-x-0 before:top-0 before:h-px before:bg-gradient-to-r before:from-transparent before:via-interactive/40 before:to-transparent",
        "hover:border-overlay-strong hover:shadow-elevation-3 hover:-translate-y-0.5",
        className,
      )}
    >
      <div className="flex items-start justify-between gap-2">
        <span className="min-w-0 break-words text-[11px] font-semibold uppercase tracking-wider text-cx-muted">
          {label}
        </span>
        {icon && <span className="shrink-0 text-cx-muted transition-colors group-hover:text-cx-text">{icon}</span>}
      </div>
      <div
        className={cn(
          "mt-2 min-w-0 font-semibold tracking-tight text-cx-text",
          isNumeric ? "text-2xl" : "text-sm leading-snug break-words",
        )}
      >
        {value}
      </div>
      {trend && (
        <div className={cn("mt-1.5 flex min-w-0 items-center gap-1 text-xs", trendColor)}>
          <TrendIcon size={12} className="shrink-0" />
          {trendLabel && <span className="min-w-0 break-words leading-snug">{trendLabel}</span>}
        </div>
      )}
    </div>
  );
}
