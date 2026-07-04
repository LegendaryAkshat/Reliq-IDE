import { useEffect } from "react";
import { useNavigate } from "@tanstack/react-router";

import { useWorkspaceStore } from "@/stores/workspaceStore";

/** Redirect legacy `/settings` route to the in-IDE Settings workspace. */
export function SettingsPage() {
  const navigate = useNavigate();
  const setActiveWorkspace = useWorkspaceStore((s) => s.setActiveWorkspace);

  useEffect(() => {
    setActiveWorkspace("settings");
    void navigate({ to: "/workspace", replace: true });
  }, [navigate, setActiveWorkspace]);

  return null;
}
