import { useEffect, useState } from "react";
import { X } from "lucide-react";

import { Button } from "@/design-system/Button";
import {
  type MainframeConnectionConfig,
  parseTn3270Url,
} from "@/lib/mainframeConnection";

export interface MainframeConnectionDialogProps {
  open: boolean;
  title?: string;
  description?: string;
  initial?: Partial<MainframeConnectionConfig> | null;
  submitLabel?: string;
  /** Panel = scoped to terminal center (sidebar stays clear). Fullscreen = entire app. */
  overlay?: "panel" | "fullscreen";
  onClose: () => void;
  onSubmit: (config: MainframeConnectionConfig) => void | Promise<void>;
}

const EMPTY: MainframeConnectionConfig = {
  host: "",
  tn3270Port: 3270,
  ftpPort: 2121,
  user: "",
  password: "",
};

export function MainframeConnectionDialog({
  open,
  title = "Mainframe connection",
  description = "Enter TN3270 and FTP credentials. Your password is kept for this app session.",
  initial,
  submitLabel = "Connect",
  overlay = "panel",
  onClose,
  onSubmit,
}: MainframeConnectionDialogProps) {
  const [logonUrl, setLogonUrl] = useState("");
  const [host, setHost] = useState("");
  const [tn3270Port, setTn3270Port] = useState("3270");
  const [ftpPort, setFtpPort] = useState("2121");
  const [user, setUser] = useState("");
  const [password, setPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (!open) return;
    const base = { ...EMPTY, ...initial };
    setLogonUrl(base.host ? `tn3270://${base.host}:${base.tn3270Port}` : "");
    setHost(base.host);
    setTn3270Port(String(base.tn3270Port));
    setFtpPort(String(base.ftpPort));
    setUser(base.user);
    setPassword(base.password);
    setError(null);
    setSubmitting(false);
  }, [open, initial]);

  useEffect(() => {
    if (!open) return;
    function onKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape" && !submitting) onClose();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose, submitting]);

  if (!open) return null;

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);

    let resolvedHost = host.trim();
    let resolvedPort = Number.parseInt(tn3270Port, 10);
    const parsed = parseTn3270Url(logonUrl);
    if (parsed) {
      resolvedHost = parsed.host;
      resolvedPort = parsed.port;
    }

    const ftp = Number.parseInt(ftpPort, 10);
    if (!resolvedHost) {
      setError("Enter a TN3270 host or logon URL.");
      return;
    }
    if (!Number.isFinite(resolvedPort) || resolvedPort <= 0) {
      setError("Enter a valid TN3270 port.");
      return;
    }
    if (!Number.isFinite(ftp) || ftp <= 0) {
      setError("Enter a valid FTP port.");
      return;
    }
    if (!user.trim()) {
      setError("Enter a mainframe user ID.");
      return;
    }
    if (!password) {
      setError("Enter a mainframe password.");
      return;
    }

    const config: MainframeConnectionConfig = {
      host: resolvedHost,
      tn3270Port: resolvedPort,
      ftpPort: ftp,
      user: user.trim(),
      password,
    };

    setSubmitting(true);
    try {
      await onSubmit(config);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Connection failed");
      setSubmitting(false);
    }
  }

  return (
    <div
      className={
        overlay === "fullscreen"
          ? "fixed inset-0 z-50 flex items-center justify-center bg-modal-scrim p-4 backdrop-blur-sm"
          : "absolute inset-0 z-20 flex items-center justify-center bg-overlay-scrim p-4 backdrop-blur-sm"
      }
      onClick={() => !submitting && onClose()}
      role="presentation"
    >
      <div
        className="w-full max-w-md overflow-hidden rounded-2xl border border-overlay-strong bg-surface-card shadow-elevation-4 animate-slide-up"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-labelledby="mainframe-connection-title"
      >
        <div className="flex items-center justify-between border-b border-overlay px-4 py-3">
          <div>
            <h2 id="mainframe-connection-title" className="text-sm font-semibold text-cx-text">
              {title}
            </h2>
            <p className="text-xs text-cx-muted">{description}</p>
          </div>
          <Button variant="ghost" size="sm" onClick={onClose} disabled={submitting} aria-label="Close">
            <X size={16} />
          </Button>
        </div>

        <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4 p-4">
          {error && (
            <div className="rounded-lg border border-cx-danger/30 bg-cx-danger/10 px-3 py-2 text-xs text-cx-danger">
              {error}
            </div>
          )}

          <div className="space-y-2">
            <label htmlFor="mf-logon-url" className="text-xs font-medium text-cx-text">
              Logon URL
            </label>
            <input
              id="mf-logon-url"
              type="text"
              value={logonUrl}
              onChange={(e) => {
                setLogonUrl(e.target.value);
                const parsed = parseTn3270Url(e.target.value);
                if (parsed) {
                  setHost(parsed.host);
                  setTn3270Port(String(parsed.port));
                }
              }}
              placeholder="tn3270://127.0.0.1:3270"
              className="input-premium w-full font-mono text-xs"
              autoFocus
            />
            <p className="text-[10px] text-cx-muted">Optional — fills host and TN3270 port below.</p>
          </div>

          <div className="grid grid-cols-3 gap-3">
            <div className="col-span-2 space-y-2">
              <label htmlFor="mf-host" className="text-xs font-medium text-cx-text">
                TN3270 host
              </label>
              <input
                id="mf-host"
                type="text"
                value={host}
                onChange={(e) => setHost(e.target.value)}
                placeholder="127.0.0.1"
                className="input-premium w-full font-mono text-xs"
              />
            </div>
            <div className="space-y-2">
              <label htmlFor="mf-tn-port" className="text-xs font-medium text-cx-text">
                Port
              </label>
              <input
                id="mf-tn-port"
                type="text"
                inputMode="numeric"
                value={tn3270Port}
                onChange={(e) => setTn3270Port(e.target.value)}
                placeholder="3270"
                className="input-premium w-full font-mono text-xs"
              />
            </div>
          </div>

          <div className="space-y-2">
            <label htmlFor="mf-ftp-port" className="text-xs font-medium text-cx-text">
              FTP port
            </label>
            <input
              id="mf-ftp-port"
              type="text"
              inputMode="numeric"
              value={ftpPort}
              onChange={(e) => setFtpPort(e.target.value)}
              placeholder="2121"
              className="input-premium w-full font-mono text-xs"
            />
            <p className="text-[10px] text-cx-muted">FTP uses the same host as TN3270.</p>
          </div>

          <div className="space-y-2">
            <label htmlFor="mf-user" className="text-xs font-medium text-cx-text">
              User ID
            </label>
            <input
              id="mf-user"
              type="text"
              value={user}
              onChange={(e) => setUser(e.target.value)}
              placeholder="HERC01"
              className="input-premium w-full font-mono text-xs"
              autoComplete="username"
            />
          </div>

          <div className="space-y-2">
            <label htmlFor="mf-password" className="text-xs font-medium text-cx-text">
              Password
            </label>
            <input
              id="mf-password"
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              placeholder="••••••••"
              className="input-premium w-full text-xs"
              autoComplete="current-password"
            />
          </div>

          <div className="flex justify-end gap-2 border-t border-overlay pt-3">
            <Button type="button" variant="ghost" size="sm" onClick={onClose} disabled={submitting}>
              Cancel
            </Button>
            <Button type="submit" size="sm" disabled={submitting}>
              {submitting ? "Connecting…" : submitLabel}
            </Button>
          </div>
        </form>
      </div>
    </div>
  );
}
