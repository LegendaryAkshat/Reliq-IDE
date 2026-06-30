import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";
import { subscribeToasts, type Toast } from "@/lib/toast";

const kindStyles = {
  info: "border-overlay-strong bg-surface-card text-cx-text",
  success: "border-cx-success/30 bg-surface-card text-cx-text",
  warning: "border-cx-warning/30 bg-surface-card text-cx-text",
  error: "border-cx-danger/30 bg-surface-card text-cx-text",
};

export function ToastHost() {
  const [toasts, setToasts] = useState<Toast[]>([]);

  useEffect(() => {
    return subscribeToasts((toast) => {
      setToasts((prev) => [...prev, toast]);
      setTimeout(() => {
        setToasts((prev) => prev.filter((t) => t.id !== toast.id));
      }, 4000);
    });
  }, []);

  if (!toasts.length) return null;

  return (
    <div className="pointer-events-none fixed bottom-14 right-4 z-[9999] flex flex-col gap-2">
      {toasts.map((t) => (
        <div
          key={t.id}
          className={cn(
            "animate-slide-up rounded-xl border px-4 py-2.5 text-sm shadow-elevation-3 backdrop-blur-md",
            kindStyles[t.kind],
          )}
        >
          {t.message}
        </div>
      ))}
    </div>
  );
}
