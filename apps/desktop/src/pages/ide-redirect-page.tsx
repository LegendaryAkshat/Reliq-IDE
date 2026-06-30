import { useEffect } from "react";
import { useNavigate } from "@tanstack/react-router";

/** Back-compat redirect: `/ide` → `/workspace` (AI_Code_Analyzer route name). */
export function IdeRedirectPage() {
  const navigate = useNavigate();

  useEffect(() => {
    void navigate({ to: "/workspace", replace: true });
  }, [navigate]);

  return null;
}
