import { cn } from "@/lib/utils";
import type { ReactNode } from "react";

interface DemoHeroProps {
  children: ReactNode;
  className?: string;
  stats?: { label: string; value: string | number }[];
}

export function DemoHero({ children, className, stats }: DemoHeroProps) {
  return (
    <div className={cn("workspace-hero relative", className)}>
      <div className="relative mx-auto max-w-5xl px-8 pb-6 pt-8">
        {children}
        {stats && stats.length > 0 && (
          <div className="mt-6 flex flex-wrap gap-3">
            {stats.map((stat, i) => (
              <div
                key={stat.label}
                className={cn(
                  "rounded-xl border border-overlay bg-surface-card/80 px-4 py-2.5 backdrop-blur-sm",
                  `stagger-${Math.min(i + 1, 5)} animate-slide-up`,
                )}
              >
                <div className="text-[10px] font-semibold uppercase tracking-wider text-cx-muted">{stat.label}</div>
                <div className="mt-0.5 text-lg font-semibold tabular-nums text-cx-text">{stat.value}</div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
