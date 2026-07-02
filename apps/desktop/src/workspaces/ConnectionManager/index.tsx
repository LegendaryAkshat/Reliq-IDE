import { useEffect, useState } from "react";

import { Plug, Plus } from "lucide-react";

import { api } from "@/api/client";

import { ShellPanels } from "@/design-system/ShellPanels";

import { AICard } from "@/design-system/AICard";

import { StatusBadge } from "@/design-system/StatusBadge";

import { Button } from "@/design-system/Button";

import { Card } from "@/design-system/Card";

import { PageHeader } from "@/design-system/PageHeader";

import { SectionLabel } from "@/design-system/SectionLabel";

import { cn } from "@/lib/utils";

import { showToast } from "@/lib/toast";



const STORAGE_KEY = "legacy-studio-connections";



interface Connection {
  id: string;
  name: string;
  host: string;
  port: number;
  environment: string;
  status: string;
  user?: string;
  ftpPort?: number;
}



const HERCULES_CONNECTION: Connection = {
  id: "hercules-local",
  name: "Hercules TK5",
  host: "127.0.0.1",
  port: 3270,
  ftpPort: 2121,
  user: "HERC01",
  environment: "LOCAL",
  status: "disconnected",
};

function loadLocal(): Connection[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    const parsed: Connection[] = raw ? JSON.parse(raw) : [];
    if (!parsed.some((c) => c.id === HERCULES_CONNECTION.id)) {
      return [HERCULES_CONNECTION, ...parsed];
    }
    return parsed;
  } catch {
    return [HERCULES_CONNECTION];
  }
}



export function ConnectionManagerWorkspace() {
  const [connections, setConnections] = useState<Connection[]>(loadLocal);
  const [connectingId, setConnectingId] = useState<string | null>(null);

  useEffect(() => {
    api.connections().then((r) => {
      const merged = [...(r.connections as unknown as Connection[]), ...loadLocal()];
      const unique = merged.filter((c, i, a) => a.findIndex((x) => x.id === c.id) === i);
      setConnections(unique);
    }).catch(() => setConnections(loadLocal()));
  }, []);

  function save(list: Connection[]) {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(list));
    setConnections(list);
  }

  async function handleConnect(c: Connection) {
    setConnectingId(c.id);
    try {
      if (c.host && c.port) {
        await api.terminalConnect(c.host, c.port, c.user ?? "HERC01", "CUL8TR");
        if (c.ftpPort) {
          await api.terminalFtpConnect(c.user ?? "HERC01", "CUL8TR");
        }
      }
      const res = await api.connectionConnect(c.id);
      const updated = connections.map((conn) =>
        conn.id === c.id ? { ...conn, status: res.status } : conn,
      );
      save(updated);
      showToast(res.message, "success");
    } catch (e) {
      showToast(e instanceof Error ? e.message : "Connection failed", "error");
    } finally {
      setConnectingId(null);
    }
  }

  const left = (
    <div className="p-4">
      <Button
        variant="secondary"
        size="sm"
        className="w-full border-dashed"
        onClick={() => save([...connections, { id: `conn-${Date.now()}`, name: "New LPAR", host: "", port: 23, environment: "DEV", status: "disconnected" }])}
        icon={<Plus size={14} />}
      >
        New Connection
      </Button>
    </div>
  );

  const center = (
    <div className="p-8 overflow-auto animate-fade-in">
      <PageHeader title="Connection Manager" subtitle="Manage mainframe LPAR connections" />
      <div className="space-y-3">
        {connections.map((c) => (
          <Card
            key={c.id}
            padding="md"
            hover
            className={cn(c.status === "connected" && "border-cx-success/20 shadow-[0_0_16px_rgba(52,211,153,0.08)]")}
          >
            <div className="flex items-center justify-between gap-4">
              <div className="flex items-center gap-3 min-w-0">
                <div className={cn(
                  "flex h-10 w-10 shrink-0 items-center justify-center rounded-xl",
                  c.status === "connected" ? "bg-cx-success/10 text-cx-success" : "bg-overlay-subtle text-cx-muted",
                )}>
                  <Plug size={18} />
                </div>
                <div className="min-w-0">
                  <div className="font-semibold tracking-tight">{c.name}</div>
                  <div className="font-mono text-xs text-cx-muted truncate">{c.host || "—"}:{c.port} · {c.environment}</div>
                </div>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                <StatusBadge status={c.status === "connected" ? "healthy" : "disconnected"} label={c.status} />
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={connectingId === c.id || c.status === "connected"}
                  onClick={() => handleConnect(c)}
                >
                  {connectingId === c.id ? "Connecting…" : c.status === "connected" ? "Connected" : "Connect"}
                </Button>
              </div>
            </div>
          </Card>
        ))}
      </div>
    </div>
  );

  const right = (
    <div className="p-4">
      <SectionLabel className="mb-3">Connection Health</SectionLabel>
      <AICard title="Status Overview" confidence={90}>
        Hercules TK5 at 127.0.0.1:3270 (TN3270) and :2121 (FTP). Use HERC01 / CUL8TR.
      </AICard>
    </div>
  );

  return <ShellPanels left={left} center={center} right={right} background="investigation" rightOpen />;
}
