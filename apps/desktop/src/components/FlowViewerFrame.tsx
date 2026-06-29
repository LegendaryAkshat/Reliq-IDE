import { useEffect, useRef } from "react";

interface FlowViewerFrameProps {
  html: string;
}

export function FlowViewerFrame({ html }: FlowViewerFrameProps) {
  const iframeRef = useRef<HTMLIFrameElement>(null);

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

  return (
    <div className="relative h-full w-full">
      <iframe
        ref={iframeRef}
        title="Analysis viewer"
        srcDoc={html}
        className="h-full w-full border-0 bg-cx-bg"
        sandbox="allow-scripts allow-same-origin"
      />
      <div className="absolute bottom-3 right-3 rounded-lg border border-white/10 bg-surface-card/95 px-3 py-1.5 text-[10px] text-cx-muted backdrop-blur-md">
        Interactive flow — zoom/pan in canvas · double-click nodes
      </div>
    </div>
  );
}
