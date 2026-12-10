import { api } from "@/api/client";

export interface MainframeConnectionConfig {
  host: string;
  tn3270Port: number;
  ftpPort: number;
  user: string;
  password: string;
}

const STORAGE_KEY = "reliq-mainframe-connection";

export function loadStoredMainframeConnection(): MainframeConnectionConfig | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as MainframeConnectionConfig;
    if (Object.hasOwn(parsed, "password")) saveStoredMainframeConnection(parsed);
    if (!parsed.host?.trim() || !parsed.user?.trim()) return null;
    return {
      host: parsed.host,
      tn3270Port: Number(parsed.tn3270Port) || 3270,
      ftpPort: Number(parsed.ftpPort) || 2121,
      user: parsed.user,
      password: "",
    };
  } catch {
    return null;
  }
}

export function saveStoredMainframeConnection(config: MainframeConnectionConfig) {
  const { host, tn3270Port, ftpPort, user } = config;
  localStorage.setItem(STORAGE_KEY, JSON.stringify({ host, tn3270Port, ftpPort, user }));
}

export function clearStoredMainframeConnection() {
  localStorage.removeItem(STORAGE_KEY);
}

/** Parse tn3270://host:port or host:port into host + port. */
export function parseTn3270Url(input: string): { host: string; port: number } | null {
  const trimmed = input.trim();
  if (!trimmed) return null;

  const withoutScheme = trimmed.replace(/^tn3270:\/\//i, "");
  if (withoutScheme.includes(":")) {
    const [host, portStr] = withoutScheme.split(":");
    const port = Number.parseInt(portStr, 10);
    if (host && Number.isFinite(port) && port > 0) {
      return { host: host.trim(), port };
    }
  }
  if (/^[\w.-]+$/.test(withoutScheme)) {
    return { host: withoutScheme, port: 3270 };
  }
  return null;
}

export async function applyMainframeConnection(config: MainframeConnectionConfig) {
  await api.terminalConnect(
    config.host,
    config.tn3270Port,
    config.user,
    config.password,
    config.ftpPort,
  );
  try {
    await api.terminalFtpConnect(config.user, config.password);
  } catch {
    // FTP may be unavailable even when TN3270 works — terminal session can still proceed.
  }
}
