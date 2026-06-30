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

  return (
    <div
      className={cn(
        "group rounded-xl border border-overlay bg-surface-card p-4 shadow-elevation-2 transition-all duration-200",
        "hover:border-overlay-strong",
        className,
      )}
    >
      <div className="flex items-start justify-between">
        <span className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">{label}</span>
        {icon && <span className="text-cx-muted transition-colors group-hover:text-cx-text">{icon}</span>}
      </div>
      <div className="mt-2 text-2xl font-semibold tracking-tight text-cx-text">{value}</div>
      {trend && (
        <div className={cn("mt-1.5 flex items-center gap-1 text-xs", trendColor)}>
          <TrendIcon size={12} />
          {trendLabel && <span>{trendLabel}</span>}
        </div>
      )}
    </div>
  );
}
