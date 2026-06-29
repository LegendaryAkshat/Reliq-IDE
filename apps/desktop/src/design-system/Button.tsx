import { cn } from "@/lib/utils";
import type { ButtonHTMLAttributes, ReactNode } from "react";

type ButtonVariant = "primary" | "secondary" | "ghost" | "danger" | "approval" | "reject" | "ai";

const variants: Record<ButtonVariant, string> = {
  primary:
    "bg-primary text-primary-on font-semibold hover:bg-primary-hover shadow-sm active:brightness-95 disabled:bg-white/10 disabled:text-cx-muted",
  secondary:
    "border border-white/10 bg-white/5 text-cx-text font-medium hover:bg-white/10 hover:border-white/15 active:bg-white/[0.07]",
  ghost:
    "text-cx-muted hover:text-cx-text hover:bg-white/5 active:bg-white/[0.07]",
  danger:
    "bg-cx-danger/15 text-cx-danger border border-cx-danger/30 font-medium hover:bg-cx-danger/25",
  approval:
    "bg-cx-success/15 text-cx-success border border-cx-success/30 font-medium hover:bg-cx-success/25",
  reject:
    "bg-cx-danger/15 text-cx-danger border border-cx-danger/30 font-medium hover:bg-cx-danger/25",
  ai:
    "bg-interactive-muted text-interactive border border-interactive/30 font-medium hover:bg-interactive/20 hover:border-interactive/50",
};

const sizes: Record<"sm" | "md" | "lg", string> = {
  sm: "px-2.5 py-1 text-xs rounded-md gap-1.5",
  md: "px-4 py-2 text-sm rounded-lg gap-2",
  lg: "px-5 py-2.5 text-sm rounded-lg gap-2",
};

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: "sm" | "md" | "lg";
  icon?: ReactNode;
}

export function Button({
  variant = "primary",
  size = "md",
  icon,
  className,
  children,
  ...props
}: ButtonProps) {
  return (
    <button
      type="button"
      className={cn(
        "inline-flex items-center justify-center transition-all duration-150 disabled:cursor-not-allowed disabled:opacity-50",
        variants[variant],
        sizes[size],
        className,
      )}
      {...props}
    >
      {icon}
      {children}
    </button>
  );
}
