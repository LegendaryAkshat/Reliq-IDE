const CONNECTION_KEY = "reliq-connection";

export interface ConnectionSettings {
  /** Base URL of the licensed RELIQ server, e.g. `http://localhost:8787` */
  remoteApiUrl: string;
  /** Bearer token from `/v1/auth/token` or your IdP */
  authToken: string;
  /** When true, API calls use HTTP instead of in-process Tauri dispatch */
  useRemoteApi: boolean;
}

const connectionDefaults: ConnectionSettings = {
  remoteApiUrl: "",
  authToken: "",
  useRemoteApi: false,
};

export function loadConnectionSettings(): ConnectionSettings {
  try {
    const raw = localStorage.getItem(CONNECTION_KEY);
    if (!raw) return connectionDefaults;
    const parsed = JSON.parse(raw) as Partial<ConnectionSettings>;
    return {
      remoteApiUrl: parsed.remoteApiUrl?.trim() ?? "",
      authToken: parsed.authToken?.trim() ?? "",
      useRemoteApi: parsed.useRemoteApi ?? false,
    };
  } catch {
    return connectionDefaults;
  }
}

export function saveConnectionSettings(settings: ConnectionSettings) {
  try {
    localStorage.setItem(CONNECTION_KEY, JSON.stringify(settings));
  } catch {
    /* ignore */
  }
}

/** Vite env fallback for packaged thin-client builds. */
export function envRemoteApiUrl(): string {
  const url = import.meta.env.VITE_RELIQ_SERVER_URL;
  return typeof url === "string" ? url.trim() : "";
}

export function resolveRemoteApiUrl(settings = loadConnectionSettings()): string | null {
  if (settings.useRemoteApi && settings.remoteApiUrl) {
    return settings.remoteApiUrl.replace(/\/$/, "");
  }
  const envUrl = envRemoteApiUrl();
  return envUrl || null;
}

export function resolveAuthToken(settings = loadConnectionSettings()): string | null {
  const token = settings.authToken.trim();
  return token || null;
}

export async function exchangeLicenseForToken(
  serverUrl: string,
  licenseKey: string,
  subject = "desktop-client",
): Promise<{ access_token: string; tenant_id: string; features: string[] }> {
  const res = await fetch(`${serverUrl.replace(/\/$/, "")}/v1/auth/token`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ license_key: licenseKey, subject }),
  });
  if (!res.ok) {
    const body = await res.json().catch(() => ({}));
    const message =
      typeof body?.error === "string" ? body.error : `Token exchange failed (${res.status})`;
    throw new Error(message);
  }
  return res.json();
}
