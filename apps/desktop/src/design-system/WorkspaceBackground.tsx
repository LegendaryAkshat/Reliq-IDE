import { cn } from "@/lib/utils";

import type { ReactNode } from "react";

import type { BackgroundVariant } from "@/stores/workspaceStore";



const variants: Record<BackgroundVariant, string> = {

  editor: "workspace-bg-editor",

  terminal: "workspace-bg-terminal",

  investigation: "workspace-bg-investigation",

  graph: "workspace-bg-graph",

  jobs: "workspace-bg-jobs",

  default: "bg-surface-workspace",

};



export function WorkspaceBackground({

  variant = "default",

  children,

  className,

}: {

  variant?: BackgroundVariant;

  children: ReactNode;

  className?: string;

}) {

  return (

    <div className={cn("relative h-full min-h-0 overflow-hidden", variants[variant], className)}>

      {children}

    </div>

  );

}



export function PanelSection({

  title,

  children,

  action,

  id,

}: {

  title: string;

  children: ReactNode;

  action?: ReactNode;

  id?: string;

}) {

  return (

    <section id={id} className="border-b border-overlay last:border-b-0">

      <div className="flex items-center justify-between px-3 py-2.5">

        <h3 className="text-[11px] font-semibold uppercase tracking-wider text-cx-muted">{title}</h3>

        {action}

      </div>

      <div className="px-2 pb-2">{children}</div>

    </section>

  );

}


