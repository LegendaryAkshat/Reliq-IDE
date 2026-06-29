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

        <div className="shrink-0 border-b border-white/[0.06] bg-surface-panel/90 px-4 py-2 backdrop-blur-md">

          {toolbar}

        </div>

      )}

      <PanelGroup direction="horizontal" className="flex-1 min-h-0">

        {leftOpen && (
          <>
            <Panel defaultSize={leftDefaultSize} minSize={14} maxSize={35}>

              <div className="flex h-full flex-col border-r border-white/[0.06] bg-surface-panel/60 backdrop-blur-sm overflow-hidden shadow-elevation-1">

                {left}

              </div>

            </Panel>

            <PanelResizeHandle className="w-px bg-white/[0.06] hover:bg-white/20 transition-colors duration-150" />
          </>
        )}

        <Panel defaultSize={centerDefaultSize} minSize={35}>

          <PanelGroup direction="vertical" className="h-full">

            <Panel defaultSize={bottomOpen ? 100 - bottomDefaultSize : 100} minSize={30}>

              <div className="flex h-full min-h-0">

                <div className="flex-1 min-w-0 overflow-hidden">{center}</div>

                {rightOpen && right && (

                  <>

                    <PanelResizeHandle className="w-px bg-white/[0.06] hover:bg-white/20 transition-colors duration-150" />

                    <div className="w-[min(340px,28vw)] shrink-0 border-l border-white/[0.06] bg-surface-panel/60 backdrop-blur-sm overflow-hidden shadow-elevation-1 ai-panel">

                      {right}

                    </div>

                  </>

                )}

              </div>

            </Panel>

            {bottomOpen && bottom && (

              <>

                <PanelResizeHandle className="h-px bg-white/[0.06] hover:bg-white/20 transition-colors duration-150" />

                <Panel defaultSize={bottomDefaultSize} minSize={15} maxSize={50}>

                  <div className="h-full border-t border-white/[0.06] bg-surface-panel/80 backdrop-blur-sm overflow-hidden shadow-elevation-2">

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


