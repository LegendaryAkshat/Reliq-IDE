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
        "flex items-center gap-3 border-b border-white/[0.06] bg-surface-panel/80 px-4 py-2 backdrop-blur-md",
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
  return <div className="h-4 w-px bg-white/10" />;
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
        "rounded-md p-1.5 text-cx-muted transition-colors hover:bg-white/5 hover:text-cx-text",
        active && "bg-white/[0.06] text-cx-text",
        className,
      )}
      {...props}
    >
      {children}
    </button>
  );
}
