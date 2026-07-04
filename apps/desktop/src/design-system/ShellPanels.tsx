import { Panel, PanelGroup, PanelResizeHandle } from "react-resizable-panels";

import type { ReactNode } from "react";

import { WorkspaceBackground } from "./WorkspaceBackground";

import type { BackgroundVariant } from "@/stores/workspaceStore";



interface ShellPanelsProps {

  left: ReactNode;

  center: ReactNode;

  right?: ReactNode;

  bottom?: ReactNode;

  toolbar?: ReactNode;

  background?: BackgroundVariant;

  rightOpen?: boolean;

  bottomOpen?: boolean;

  leftOpen?: boolean;

  leftDefaultSize?: number;

  rightDefaultSize?: number;

  bottomDefaultSize?: number;

}



export function ShellPanels({

  left,

  center,

  right,

  bottom,

  toolbar,

  background = "default",

  rightOpen = true,

  bottomOpen = false,

  leftOpen = true,

  leftDefaultSize = 20,

  rightDefaultSize = 22,

  bottomDefaultSize = 28,

}: ShellPanelsProps) {

  const centerDefaultSize = leftOpen
    ? rightOpen
      ? 100 - leftDefaultSize - rightDefaultSize
      : 100 - leftDefaultSize
    : rightOpen
      ? 100 - rightDefaultSize
      : 100;

  return (

    <WorkspaceBackground variant={background} className="flex flex-1 flex-col min-h-0">

      {toolbar && (

        <div className="shrink-0 border-b border-overlay bg-surface-panel/90 px-4 py-2 backdrop-blur-md">

          {toolbar}

        </div>

      )}

      <PanelGroup direction="horizontal" className="flex-1 min-h-0">

        {leftOpen && (
          <>
            <Panel defaultSize={leftDefaultSize} minSize={14} maxSize={35} className="min-h-0 flex flex-col">

              <div className="flex h-full min-h-0 flex-col overflow-hidden border-r border-overlay bg-surface-panel/60 backdrop-blur-sm shadow-elevation-1">

                {left}

              </div>

            </Panel>

            <PanelResizeHandle className="w-px bg-overlay-muted hover:bg-overlay-muted transition-colors duration-150" />
          </>
        )}

        <Panel defaultSize={centerDefaultSize} minSize={35} className="min-h-0 flex flex-col">

          <PanelGroup direction="vertical" className="h-full min-h-0">

            <Panel defaultSize={bottomOpen ? 100 - bottomDefaultSize : 100} minSize={30} className="min-h-0 flex flex-col">

              <div className="flex h-full min-h-0">

                <div className="flex min-h-0 flex-1 flex-col overflow-hidden">{center}</div>

                {rightOpen && right && (

                  <>

                    <PanelResizeHandle className="w-px bg-overlay-muted hover:bg-overlay-muted transition-colors duration-150" />

                    <div className="flex h-full min-h-0 w-[min(380px,32vw)] shrink-0 flex-col overflow-hidden border-l border-interactive/15 bg-surface-panel/70 backdrop-blur-md shadow-elevation-1 ai-panel">

                      <div className="flex min-h-0 flex-1 flex-col">{right}</div>

                    </div>

                  </>

                )}

              </div>

            </Panel>

            {bottomOpen && bottom && (

              <>

                <PanelResizeHandle className="h-px bg-overlay-muted hover:bg-overlay-muted transition-colors duration-150" />

                <Panel defaultSize={bottomDefaultSize} minSize={15} maxSize={50} className="min-h-0 flex flex-col">

                  <div className="flex h-full min-h-0 flex-col overflow-hidden border-t border-overlay bg-surface-panel/80 backdrop-blur-sm shadow-elevation-2">

                    {bottom}

                  </div>

                </Panel>

              </>

            )}

          </PanelGroup>

        </Panel>

      </PanelGroup>

    </WorkspaceBackground>

  );

}


