import { cn } from "@/lib/utils";
import type { ReactNode } from "react";

interface ToolbarProps {
  children: ReactNode;
  className?: string;
  left?: ReactNode;
  right?: ReactNode;
}

export function Toolbar({ children, className, left, right }: ToolbarProps) {
  return (
    <div
      className={cn(
        "relative flex items-center gap-3 border-b border-overlay bg-surface-panel/85 px-4 py-2 backdrop-blur-xl before:pointer-events-none before:absolute before:inset-x-0 before:top-0 before:h-px before:bg-gradient-to-r before:from-transparent before:via-interactive/25 before:to-transparent",
        className,
      )}
    >
      {left}
      <div className="flex flex-1 items-center gap-3">{children}</div>
      {right}
    </div>
  );
}

export function ToolbarDivider() {
  return <div className="h-4 w-px bg-overlay-strong" />;
}

export function ToolbarButton({
  children,
  active,
  className,
  ...props
}: React.ButtonHTMLAttributes<HTMLButtonElement> & { active?: boolean }) {
  return (
    <button
      type="button"
      className={cn(
        "rounded-md p-1.5 text-cx-muted transition-colors hover:bg-overlay-subtle hover:text-cx-text",
        active && "bg-overlay-muted text-cx-text",
        className,
      )}
      {...props}
    >
      {children}
    </button>
  );
}
