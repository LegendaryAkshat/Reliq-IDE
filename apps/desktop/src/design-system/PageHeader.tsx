import { ChevronRight } from "lucide-react";
import { cn } from "@/lib/utils";
import type { ReactNode } from "react";

export type BreadcrumbItem = string | { label: string; onClick?: () => void };

interface PageHeaderProps {
  title: string;
  subtitle?: string;
  breadcrumbs?: BreadcrumbItem[];
  actions?: ReactNode;
  className?: string;
  gradient?: boolean;
}

function crumbLabel(crumb: BreadcrumbItem): string {
  return typeof crumb === "string" ? crumb : crumb.label;
}

export function PageHeader({ title, subtitle, breadcrumbs, actions, className, gradient = false }: PageHeaderProps) {
  return (
    <header
      className={cn(
        "mb-6 animate-slide-up",
        gradient && "relative -mx-4 -mt-4 mb-8 rounded-b-xl px-4 pb-6 pt-4",
        gradient && "bg-gradient-to-b from-[var(--hero-gradient)] to-transparent",
        className,
      )}
    >
      {breadcrumbs && breadcrumbs.length > 0 && (
        <nav className="mb-2 flex items-center gap-1 text-xs text-cx-muted">
          {breadcrumbs.map((crumb, i) => {
            const label = crumbLabel(crumb);
            const isLast = i === breadcrumbs.length - 1;
            const onClick = !isLast && typeof crumb === "object" ? crumb.onClick : undefined;

            return (
              <span key={`${label}-${i}`} className="flex items-center gap-1">
                {i > 0 && <ChevronRight size={12} className="opacity-50" />}
                {onClick ? (
                  <button
                    type="button"
                    onClick={onClick}
                    className="cursor-pointer transition-colors hover:text-cx-text hover:underline"
                  >
                    {label}
                  </button>
                ) : (
                  <span className={cn(isLast && "text-cx-text font-medium")}>{label}</span>
                )}
              </span>
            );
          })}
        </nav>
      )}
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="bg-gradient-to-r from-cx-text to-cx-muted bg-clip-text text-xl font-semibold tracking-tight text-transparent">
            {title}
          </h1>
          {subtitle && <p className="mt-1 text-sm text-cx-muted">{subtitle}</p>}
        </div>
        {actions && <div className="flex shrink-0 items-center gap-2">{actions}</div>}
      </div>
    </header>
  );
}
