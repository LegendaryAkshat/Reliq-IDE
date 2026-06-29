import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";
import { ReliqLogo } from "@reliq/icons";

export function TitleBar() {
  const [isMaximized, setIsMaximized] = useState(false);
  const appWindow = getCurrentWindow();

  useEffect(() => {
    const checkMaximized = async () => {
      try {
        const maximized = await appWindow.isMaximized();
        setIsMaximized(maximized);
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
  }, [appWindow]);

  const handleMinimize = () => {
    appWindow.minimize().catch(err => console.error(err));
  };

  const handleMaximize = async () => {
    try {
      await appWindow.toggleMaximize();
      const maximized = await appWindow.isMaximized();
      setIsMaximized(maximized);
    } catch (err) {
      console.error(err);
    }
  };

  const handleClose = () => {
    appWindow.close().catch(err => console.error(err));
  };

  return (
    <div
      className="relative flex h-9 w-full select-none items-center justify-between border-b border-white/[0.06] bg-surface-panel px-3 text-cx-muted glass-panel z-50 shrink-0 animate-fade-in"
      style={{ userSelect: "none" }}
    >
      {/* Draggable background area */}
      <div 
        data-tauri-drag-region 
        className="absolute inset-0 z-0 cursor-default" 
      />

      {/* Left: App Icon & Name */}
      <div className="relative z-10 flex items-center gap-2 pointer-events-none">
        <ReliqLogo size={14} />
        <span className="text-[11px] font-semibold tracking-widest text-[#f5e6c0] opacity-80 pl-1">RELIQ</span>
      </div>

      {/* Center: System Title */}
      <div className="relative z-10 text-[11px] font-normal text-white/40 pointer-events-none tracking-wide hidden sm:block">
        Engineering the Future of Legacy Systems
      </div>

      {/* Right: Window Controls */}
      <div className="relative z-10 flex items-center">
        <button
          onClick={handleMinimize}
          className="flex h-9 w-11 items-center justify-center text-white/50 transition-colors hover:bg-white/[0.06] hover:text-white"
          title="Minimize"
        >
          <Minus size={13} />
        </button>
        <button
          onClick={handleMaximize}
          className="flex h-9 w-11 items-center justify-center text-white/50 transition-colors hover:bg-white/[0.06] hover:text-white"
          title={isMaximized ? "Restore Down" : "Maximize"}
        >
          <Square size={10} className={isMaximized ? "scale-90 border border-current" : ""} />
        </button>
        <button
          onClick={handleClose}
          className="flex h-9 w-11 items-center justify-center text-white/50 transition-colors hover:bg-red-600 hover:text-white"
          title="Close"
        >
          <X size={13} />
        </button>
      </div>
    </div>
  );
}
export default TitleBar;
