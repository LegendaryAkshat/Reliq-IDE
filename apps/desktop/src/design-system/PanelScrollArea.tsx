import { cn } from "@/lib/utils";
import type { ReactNode } from "react";

interface PanelScrollAreaProps {
  children: ReactNode;
  className?: string;
  /** Applied to the outer scroll container (height / flex in nested hosts). */
  outerClassName?: string;
}

/** Standard scroll container for shell panel slots (center, right, left). */
export function PanelScrollArea({ children, className, outerClassName }: PanelScrollAreaProps) {
  return (
    <div className={cn("h-full min-h-0 flex-1 overflow-y-auto", outerClassName)}>
      <div className={cn("flex flex-col pb-8 [&>*]:shrink-0", className)}>{children}</div>
    </div>
  );
}
