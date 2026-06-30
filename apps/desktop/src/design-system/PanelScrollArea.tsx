import { cn } from "@/lib/utils";
import type { ReactNode } from "react";

interface PanelScrollAreaProps {
  children: ReactNode;
  className?: string;
}

/** Standard scroll container for shell panel slots (center, right, left). */
export function PanelScrollArea({ children, className }: PanelScrollAreaProps) {
  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <div className={cn("flex flex-col [&>*]:shrink-0", className)}>{children}</div>
    </div>
  );
}
