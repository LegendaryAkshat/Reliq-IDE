import { useCallback, useEffect, useState, type MouseEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";

import { ProductBrand } from "@/design-system/ProductBrand";
import { isTauri } from "@/lib/tauri";
import { isCardDemoProject } from "@/lib/demoMode";
import { useWorkspaceStore } from "@/stores/workspaceStore";

export function TitleBar() {
  const [isMaximized, setIsMaximized] = useState(false);
  const inTauri = isTauri();
  const rootPath = useWorkspaceStore((s) => s.rootPath);
  const showCardDemoChip = isCardDemoProject() || (rootPath?.toLowerCase().includes("carddemo") ?? false);

  const handleDragMouseDown = useCallback(
    (event: MouseEvent<HTMLDivElement>) => {
      if (!inTauri || event.button !== 0) return;
      if ((event.target as HTMLElement).closest("button")) return;

      const appWindow = getCurrentWindow();

      if (event.detail === 2) {
        appWindow.toggleMaximize().catch((err) => console.error(err));
        return;
      }

      appWindow.startDragging().catch((err) => console.error("Failed to start dragging:", err));
    },
    [inTauri],
  );

  useEffect(() => {
    if (!inTauri) return;

    const appWindow = getCurrentWindow();
    const checkMaximized = async () => {
      try {
        setIsMaximized(await appWindow.isMaximized());
      } catch (err) {
        console.error("Failed to check maximized state:", err);
      }
    };
    checkMaximized();

    const unlisten = appWindow.onResized(() => {
      checkMaximized();
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [inTauri]);

  const handleMinimize = () => {
    getCurrentWindow().minimize().catch((err) => console.error(err));
  };

  const handleMaximize = async () => {
    try {
      const appWindow = getCurrentWindow();
      await appWindow.toggleMaximize();
      setIsMaximized(await appWindow.isMaximized());
    } catch (err) {
      console.error(err);
    }
  };

  const handleClose = () => {
    getCurrentWindow().close().catch((err) => console.error(err));
  };

  if (!inTauri) {
    return null;
  }

  return (
    <div
      data-tauri-drag-region
      onMouseDown={handleDragMouseDown}
      className="relative z-50 flex h-10 w-full shrink-0 cursor-default select-none items-center justify-between border-b border-overlay/80 bg-surface-panel/90 px-2 backdrop-blur-xl"
      style={{ userSelect: "none" }}
    >
      {/* Draggable brand — matches ActivityBar / StatusBar LS monogram */}
      <div className="pointer-events-none flex min-w-0 items-center gap-2 pl-1" data-tauri-drag-region>
        <ProductBrand size="sm" logoOnly />
        <span className="truncate text-[11px] font-semibold tracking-tight text-cx-text">Reliq</span>
        {showCardDemoChip && (
          <span className="rounded-md border border-[#c5a059]/30 bg-[#c5a059]/10 px-1.5 py-0.5 text-[9px] font-medium tracking-wide text-[#d4af37]">
            Demo · CardDemo
          </span>
        )}
      </div>

      <div
        className="mx-2 hidden flex-1 text-center text-[10px] tracking-wide text-cx-muted sm:block"
        data-tauri-drag-region
      >
        AI-native mainframe intelligence
      </div>

      <div className="pointer-events-none absolute inset-x-0 bottom-0 h-px bg-gradient-to-r from-transparent via-interactive/20 to-transparent" />

      <div className="flex items-center">
        <button
          type="button"
          onMouseDown={(event) => event.stopPropagation()}
          onClick={handleMinimize}
          className="flex h-9 w-11 items-center justify-center text-cx-muted transition-colors hover:bg-overlay-hover hover:text-cx-text"
          title="Minimize"
        >
          <Minus size={13} />
        </button>
        <button
          type="button"
          onMouseDown={(event) => event.stopPropagation()}
          onClick={handleMaximize}
          className="flex h-9 w-11 items-center justify-center text-cx-muted transition-colors hover:bg-overlay-hover hover:text-cx-text"
          title={isMaximized ? "Restore" : "Maximize"}
        >
          <Square size={10} className={isMaximized ? "scale-90 border border-current" : ""} />
        </button>
        <button
          type="button"
          onMouseDown={(event) => event.stopPropagation()}
          onClick={handleClose}
          className="flex h-9 w-11 items-center justify-center text-cx-muted transition-colors hover:bg-red-600/90 hover:text-white"
          title="Close"
        >
          <X size={13} />
        </button>
      </div>
    </div>
  );
}

export default TitleBar;
