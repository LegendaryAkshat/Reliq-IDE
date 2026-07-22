import { useEffect, useState } from 'react';
import { ReliqLogo } from '@reliq/icons';
import { Button } from '@reliq/ui';
import { useNavigate } from '@tanstack/react-router';
import { motion } from 'framer-motion';
import { useWorkspaceStore } from '@/stores/workspace-store';
import { api } from '@/api/client';
import { invoke } from '@tauri-apps/api/core';

export function SplashLoginPanel() {
  const navigate = useNavigate();
  const setProject = useWorkspaceStore((s) => s.setProject);
  const setMainframeConnection = useWorkspaceStore((s) => s.setMainframeConnection);
  const setMainframeConnectionConfigured = useWorkspaceStore((s) => s.setMainframeConnectionConfigured);

  // Mode: standard login vs direct connect
  const [mode, setMode] = useState<'login' | 'direct'>('login');

  // Login inputs
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');

  // Mainframe inputs
  const [host, setHost] = useState('');
  const [port, setPort] = useState('');
  const [username, setUsername] = useState('');
  const [mainframePassword, setMainframePassword] = useState('');
  const [ftpPort, setFtpPort] = useState('');

  const [error, setError] = useState<string | null>(null);
  const [demoWarning, setDemoWarning] = useState(false);
  const [connecting, setConnecting] = useState(false);
  const [ssoConfigured, setSsoConfigured] = useState(false);

  useEffect(() => {
    void api
      .getAuthSettings()
      .then((s) => setSsoConfigured(Boolean(s.oidc_configured)))
      .catch(() =>
        api
          .health()
          .then((h) => setSsoConfigured(Boolean(h.oidc_configured)))
          .catch(() => undefined),
      );
  }, []);

  const handleSignIn = () => {
    setError(null);
    setDemoWarning(false);
    if (!email.trim() || !password) {
      setError('Please enter both email and password.');
      return;
    }

    const demoUser =
      (import.meta.env.VITE_RELIQ_DEMO_USER as string | undefined)?.trim() ||
      (import.meta.env.RELIQ_DEMO_USER as string | undefined)?.trim();
    const demoPassword =
      (import.meta.env.VITE_RELIQ_DEMO_PASSWORD as string | undefined) ||
      (import.meta.env.RELIQ_DEMO_PASSWORD as string | undefined);
    const demoModeOpen =
      import.meta.env.VITE_RELIQ_DEMO === '1' ||
      Boolean(import.meta.env.DEV);

    const enterApp = () => {
      setMainframeConnection(null);
      setMainframeConnectionConfigured(false);
      void navigate({ to: '/welcome' });
    };

    if (demoUser && demoPassword) {
      if (email.trim() === demoUser && password === demoPassword) {
        enterApp();
      } else {
        setError('Invalid credentials.');
      }
      return;
    }

    if (demoModeOpen) {
      setDemoWarning(true);
      enterApp();
      return;
    }

    setError(
      'Demo login is disabled. Set VITE_RELIQ_DEMO_USER and VITE_RELIQ_DEMO_PASSWORD, or enable VITE_RELIQ_DEMO=1.',
    );
  };

  const handleMainframeConnect = async () => {
    setError(null);
    if (!host.trim() || !port.trim() || !username.trim() || !mainframePassword) {
      setError('Please fill in all mainframe connection fields.');
      return;
    }
    const tn3270Port = parseInt(port.trim(), 10);
    const resolvedFtpPort = ftpPort.trim() ? parseInt(ftpPort.trim(), 10) : 2121;
    if (!Number.isFinite(tn3270Port) || tn3270Port <= 0) {
      setError('Enter a valid TN3270 port.');
      return;
    }
    if (!Number.isFinite(resolvedFtpPort) || resolvedFtpPort <= 0) {
      setError('Enter a valid FTP port.');
      return;
    }
    setConnecting(true);
    try {
      const connection = {
        host: host.trim(),
        tn3270Port,
        ftpPort: resolvedFtpPort,
        user: username.trim(),
        password: mainframePassword,
      };

      // 1. Establish stateful connection in Rust backend
      await invoke('call_codebase_api', {
        method: 'POST',
        path: '/terminal/connect',
        query: null,
        body: {
          host: connection.host,
          port: connection.tn3270Port,
          user: connection.user,
          password: connection.password,
          ftp_port: connection.ftpPort,
        },
      });

      try {
        await invoke('call_codebase_api', {
          method: 'POST',
          path: '/terminal/ftp-connect',
          query: null,
          body: {
            user: connection.user,
            password: connection.password,
          },
        });
      } catch {
        // FTP optional at login — datasets may be unavailable until emulator is up.
      }

      setMainframeConnection(connection, { directLogin: true });
      const reg = await api.registerProject('./mainframe_workspace', 'Direct Mainframe Connection');
      setProject(reg.project_id, reg.root_path, 'Direct Mainframe Connection');
      useWorkspaceStore.getState().setActiveWorkspace('terminal');
      void navigate({ to: '/workspace' });
    } catch (err: any) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setConnecting(false);
    }
  };

  return (
    <motion.div
      initial={{ opacity: 0, y: 20, scale: 0.98 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      transition={{ duration: 0.5, ease: [0.4, 0, 0.2, 1] }}
      className="w-full max-w-md rounded-[var(--radius-lg)] border border-[#c5a059]/40 bg-black/75 p-8 shadow-[0_24px_64px_rgba(0,0,0,0.6)] backdrop-blur-xl"
    >
      <div className="mb-6 text-center flex flex-col items-center">
        {/* Small Compass Logo */}
        <div className="relative mb-3 flex h-16 w-16 items-center justify-center">
          <div className="absolute h-14 w-14 rounded-full border border-[#c5a059]/30 flex items-center justify-center">
            <div className="absolute h-10 w-10 rounded-full border border-[#c5a059]/50 bg-black/60" />
          </div>
          <div className="relative z-10">
            <ReliqLogo size={32} />
          </div>
        </div>

        <h1 className="text-[#f5e6c0] text-2xl font-extrabold tracking-[0.3em] pl-[0.3em] mb-1">
          Reliq
        </h1>
        <div className="w-6 h-[1px] bg-[#c5a059]/30 my-2" />

        <p className="mt-1 text-[length:var(--font-size-xs)] text-white/50">
          Understand legacy. Build the future.
        </p>
        {ssoConfigured && (
          <p className="mt-2 rounded border border-[#c5a059]/40 bg-[#c5a059]/10 px-2 py-1 text-[10px] font-semibold uppercase tracking-wider text-[#d4af37]">
            SSO configured
          </p>
        )}
      </div>

      {/* Tabs */}
      <div className="flex border-b border-[#c5a059]/20 mb-6">
        <button
          onClick={() => { setMode('login'); setError(null); }}
          className={`flex-1 pb-3 text-[length:var(--font-size-xs)] font-bold tracking-wider uppercase transition-colors outline-none ${
            mode === 'login'
              ? 'text-[#d4af37] border-b-2 border-[#d4af37]'
              : 'text-zinc-500 hover:text-zinc-300'
          }`}
        >
          Sign In
        </button>
        <button
          onClick={() => { setMode('direct'); setError(null); }}
          className={`flex-1 pb-3 text-[length:var(--font-size-xs)] font-bold tracking-wider uppercase transition-colors outline-none ${
            mode === 'direct'
              ? 'text-[#d4af37] border-b-2 border-[#d4af37]'
              : 'text-zinc-500 hover:text-zinc-300'
          }`}
        >
          Direct Connect
        </button>
      </div>

      <div className="space-y-4">
        {error && (
          <div className="rounded border border-red-900/30 bg-red-950/40 px-3 py-2 text-center text-[length:var(--font-size-xs)] font-medium text-red-400">
            {error}
          </div>
        )}

        {mode === 'login' ? (
          <>
            <div className="space-y-2">
              <label htmlFor="splash-email" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90 font-medium">
                Email
              </label>
              <input
                id="splash-email"
                type="email"
                value={email}
                onChange={(e) => { setEmail(e.target.value); setError(null); }}
                placeholder="engineer@enterprise.com"
                className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
              />
            </div>
            <div className="space-y-2">
              <label htmlFor="splash-password" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90 font-medium">
                Password
              </label>
              <input
                id="splash-password"
                type="password"
                value={password}
                onChange={(e) => { setPassword(e.target.value); setError(null); }}
                placeholder="Enter your password"
                className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
              />
            </div>
            <Button
              className="w-full border border-[#c5a059]/50 bg-[#c5a059]/20 text-[#f5e6c0] hover:bg-[#c5a059]/35"
              size="lg"
              onClick={handleSignIn}
            >
              Sign In
            </Button>
            {demoWarning && (
              <p className="text-center text-[length:var(--font-size-xs)] text-amber-400/90 font-medium">
                Demo mode: any non-empty credentials accepted. Do not use in production.
              </p>
            )}
            <p className="text-center text-[length:var(--font-size-xs)] text-[#d4af37]/50 font-medium">
              {import.meta.env.DEV || import.meta.env.VITE_RELIQ_DEMO === '1'
                ? 'Dev / demo build: any non-empty email and password signs you in.'
                : 'Configure VITE_RELIQ_DEMO_USER / VITE_RELIQ_DEMO_PASSWORD for locked demo auth, or VITE_RELIQ_DEMO=1 for open demo.'}
            </p>
          </>
        ) : (
          <>
            <div className="grid grid-cols-3 gap-3">
              <div className="col-span-2 space-y-2">
                <label htmlFor="mf-host" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90 font-medium">
                  Mainframe Host
                </label>
                <input
                  id="mf-host"
                  type="text"
                  value={host}
                  onChange={(e) => { setHost(e.target.value); setError(null); }}
                  placeholder="127.0.0.1"
                  className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
                />
              </div>
              <div className="space-y-2">
                <label htmlFor="mf-port" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90 font-medium">
                  Port
                </label>
                <input
                  id="mf-port"
                  type="text"
                  value={port}
                  onChange={(e) => { setPort(e.target.value); setError(null); }}
                  placeholder="3270"
                  className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
                />
              </div>
            </div>
            <div className="space-y-2">
              <label htmlFor="mf-user" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90 font-medium">
                Username
              </label>
              <input
                id="mf-user"
                type="text"
                value={username}
                onChange={(e) => { setUsername(e.target.value); setError(null); }}
                placeholder="HERC01"
                className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
              />
            </div>
            <div className="space-y-2">
              <label htmlFor="mf-pass" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90 font-medium">
                Password
              </label>
              <input
                id="mf-pass"
                type="password"
                value={mainframePassword}
                onChange={(e) => { setMainframePassword(e.target.value); setError(null); }}
                placeholder="••••••••"
                className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
              />
            </div>
            <div className="space-y-2">
              <label htmlFor="mf-ftp-port" className="text-[length:var(--font-size-sm)] text-[#d4af37]/90 font-medium">
                FTP Port
              </label>
              <input
                id="mf-ftp-port"
                type="text"
                value={ftpPort}
                onChange={(e) => { setFtpPort(e.target.value); setError(null); }}
                placeholder="2121"
                className="h-11 w-full rounded-[var(--radius-md)] border border-[#c5a059]/30 bg-black/60 px-3 text-[length:var(--font-size-sm)] text-white placeholder:text-white/40 outline-none focus:border-[#d4af37] focus:ring-2 focus:ring-[#d4af37]/20"
              />
            </div>
            <Button
              className="w-full border border-[#c5a059]/50 bg-[#c5a059]/20 text-[#f5e6c0] hover:bg-[#c5a059]/35 flex items-center justify-center gap-2"
              size="lg"
              onClick={handleMainframeConnect}
              disabled={connecting}
            >
              {connecting ? 'Connecting...' : 'Connect to Mainframe'}
            </Button>
            <p className="text-center text-[9px] text-[#c5a059]/60 font-mono tracking-wider">
              SECURE LPAR PROTOCOL · TN3270 DIRECT CONNECT
            </p>
          </>
        )}
      </div>
    </motion.div>
  );
}
