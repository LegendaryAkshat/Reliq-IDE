import { useEffect, useRef } from "react";

import { isDarkTheme } from "@/lib/theme";
import { useSettingsStore } from "@/stores/settingsStore";

interface FlowViewerFrameProps {
  html: string;
}

export function FlowViewerFrame({ html }: FlowViewerFrameProps) {
  const iframeRef = useRef<HTMLIFrameElement>(null);
  const theme = useSettingsStore((s) => s.theme);

  useEffect(() => {
    const iframe = iframeRef.current;
    if (!iframe) return;

    function onMessage(e: MessageEvent) {
      if (e.data?.type === "flow-navigate" && e.data.line) {
        iframe?.contentWindow?.postMessage({ type: "scroll-to-line", line: e.data.line }, "*");
      }
    }

    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, []);

  useEffect(() => {
    const iframe = iframeRef.current;
    if (!iframe) return;

    const viewerTheme = isDarkTheme(theme) ? "dark" : "light";

    function sendTheme() {
      iframeRef.current?.contentWindow?.postMessage({ type: "set-theme", theme: viewerTheme }, "*");
    }

    sendTheme();
    iframe.addEventListener("load", sendTheme);
    return () => iframe.removeEventListener("load", sendTheme);
  }, [html, theme]);

  return (
    <div className="relative h-full w-full bg-surface-workspace">
      <iframe
        ref={iframeRef}
        title="Analysis viewer"
        srcDoc={html}
        className="h-full w-full border-0 bg-surface-workspace"
        sandbox="allow-scripts allow-same-origin"
      />
      <div className="glass-panel absolute bottom-3 right-3 rounded-xl px-3 py-1.5 text-[10px] text-cx-muted shadow-elevation-2">
        Interactive flow — zoom/pan in canvas · double-click nodes
      </div>
    </div>
  );
}
