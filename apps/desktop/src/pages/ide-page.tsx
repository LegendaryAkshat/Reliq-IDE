import { useEffect } from 'react';
import { useNavigate } from '@tanstack/react-router';
import { useWorkspaceStore } from '@/stores/workspace-store';
import { waitForBackend } from '@/api/client';
import { startBackendSidecar } from '@/lib/tauri';
import { AppShell } from '@/shell/AppShell';
import { ToastHost } from '@/components/ToastHost';

export function IdePage() {
  const navigate = useNavigate();
  const projectId = useWorkspaceStore((s) => s.projectId);
  const setBackendReady = useWorkspaceStore((s) => s.setBackendReady);
  const setCommandPaletteOpen = useWorkspaceStore((s) => s.setCommandPaletteOpen);

  useEffect(() => {
    if (!projectId) {
      navigate({ to: '/workspace', replace: true });
    }
  }, [projectId, navigate]);

  useEffect(() => {
    startBackendSidecar();
    waitForBackend(20, 500).then(setBackendReady);
  }, [setBackendReady]);

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      if ((e.ctrlKey || e.metaKey) && e.key === "k") {
        e.preventDefault();
        setCommandPaletteOpen(true);
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [setCommandPaletteOpen]);

  if (!projectId) {
    return null;
  }

  return (
    <div className="h-full w-full overflow-hidden bg-[rgb(var(--color-background-primary))]">
      <AppShell />
      <ToastHost />
    </div>
  );
}
export default IdePage;
