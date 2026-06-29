import { ChevronRight } from "lucide-react";
import { cn } from "@/lib/utils";
import type { ReactNode } from "react";

interface PageHeaderProps {
  title: string;
  subtitle?: string;
  breadcrumbs?: string[];
  actions?: ReactNode;
  className?: string;
  gradient?: boolean;
}

export function PageHeader({ title, subtitle, breadcrumbs, actions, className, gradient = false }: PageHeaderProps) {
  return (
    <header
      className={cn(
        "mb-6 animate-slide-up",
        gradient && "relative -mx-4 -mt-4 mb-8 rounded-b-xl px-4 pb-6 pt-4",
        gradient && "bg-gradient-to-b from-white/[0.03] to-transparent",
        className,
      )}
    >
      {breadcrumbs && breadcrumbs.length > 0 && (
        <nav className="mb-2 flex items-center gap-1 text-xs text-cx-muted">
          {breadcrumbs.map((crumb, i) => (
            <span key={i} className="flex items-center gap-1">
              {i > 0 && <ChevronRight size={12} className="opacity-50" />}
              <span className={cn(i === breadcrumbs.length - 1 && "text-cx-text font-medium")}>{crumb}</span>
            </span>
          ))}
        </nav>
      )}
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight text-cx-text">{title}</h1>
          {subtitle && <p className="mt-1 text-sm text-cx-muted">{subtitle}</p>}
        </div>
        {actions && <div className="flex shrink-0 items-center gap-2">{actions}</div>}
      </div>
    </header>
  );
}
