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
        "rounded-xl border border-overlay bg-surface-card",
        elevated && "shadow-elevation-2",
        hover && "transition-all duration-200 hover:border-overlay-strong hover:shadow-elevation-3 hover:-translate-y-0.5",
        paddingMap[padding],
        className,
      )}
      {...props}
    >
      {children}
    </div>
  );
}
