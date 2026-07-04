import { cn } from "@/lib/utils";
import type { HTMLAttributes, ReactNode } from "react";

interface CardProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
  hover?: boolean;
  padding?: "none" | "sm" | "md" | "lg";
  elevated?: boolean;
}

const paddingMap = {
  none: "",
  sm: "p-3",
  md: "p-4",
  lg: "p-6",
};

export function Card({ children, hover = false, padding = "md", elevated = true, className, ...props }: CardProps) {
  return (
    <div
      className={cn(
        "relative rounded-xl border border-overlay bg-surface-card",
        elevated && "shadow-elevation-2",
        hover &&
          "transition-all duration-300 hover:border-interactive/25 hover:shadow-elevation-3 hover:-translate-y-0.5",
        paddingMap[padding],
        className,
      )}
      {...props}
    >
      {elevated && (
        <div className="pointer-events-none absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-interactive/30 to-transparent" />
      )}
      {children}
    </div>
  );
}
