import { ChevronRightIcon, ReliqLogo, WorkspaceIcon } from '@reliq/icons';
import { SUPPORTED_LANGUAGES } from '@reliq/shared';
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle } from '@reliq/ui';
import { Link, useNavigate } from '@tanstack/react-router';
import { motion } from 'framer-motion';
import { useState } from 'react';
import { useWorkspaceStore } from '@/stores/workspace-store';
import { api, waitForBackend } from '@/api/client';
import { pickFolder } from '@/lib/tauri';
import { Loader2 } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';

const workspaces = [
  {
    id: 'mainframe-modernization',
    name: 'Mainframe Modernization',
    description: 'COBOL, JCL, and CICS analysis workspace',
  },
  {
    id: 'payments-core',
    name: 'Payments Core',
    description: 'DB2 and IMS dependency mapping',
  },
  {
    id: 'batch-operations',
    name: 'Batch Operations',
    description: 'JCL job flow and VSAM dataset inventory',
  },
];

export function WorkspacePage() {
  const navigate = useNavigate();
  const setProject = useWorkspaceStore((s) => s.setProject);
  const setBackendReady = useWorkspaceStore((s) => s.setBackendReady);
  const [loadingWorkspaceId, setLoadingWorkspaceId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Mainframe direct connection states
  const [host, setHost] = useState('mainframe.lpar.com');
  const [port, setPort] = useState('23');
  const [username, setUsername] = useState('IBMUSER');
  const [password, setPassword] = useState('password123');
  const [connecting, setConnecting] = useState(false);
  const [showForm, setShowForm] = useState(false);

  async function handleOpenWorkspace(workspaceId: string, workspaceName: string) {
    setError(null);
    setLoadingWorkspaceId(workspaceId);
    try {
      // 1. Wait for backend (up to 5s)
      const ok = await waitForBackend(10, 500);
      setBackendReady(ok);
      if (!ok) {
        throw new Error("Local legacy analysis backend is offline. Please make sure the app backend is active.");
      }

      // 2. Select folder via native dialogue
      const picked = await pickFolder();
      if (!picked) {
        setLoadingWorkspaceId(null);
        return; // User cancelled
      }

      // 3. Register codebase folder with local service
      const reg = await api.registerProject(picked, workspaceName);
      setProject(reg.project_id, reg.root_path, workspaceName);

      // 4. Trigger build in background
      api.estateBuild(reg.project_id).catch(() => {});

      // 5. Navigate to IDE
      navigate({ to: '/ide' });
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to open codebase folder.");
      setLoadingWorkspaceId(null);
    }
  }

  async function handleMainframeConnect() {
    setError(null);
    if (!host.trim() || !port.trim() || !username.trim() || !password) {
      setError('Please fill in all mainframe details.');
      return;
    }
    setConnecting(true);
    try {
      // 1. Wait for backend
      const ok = await waitForBackend(10, 500);
      setBackendReady(ok);
      if (!ok) {
        throw new Error("Local legacy analysis backend is offline. Please make sure the app backend is active.");
      }

      // 2. Establish stateful connection in Rust backend
      await invoke('call_codebase_api', {
        method: 'POST',
        path: '/terminal/connect',
        query: null,
        body: {
          host: host.trim(),
          port: parseInt(port.trim(), 10),
          user: username.trim(),
          password: password,
        },
      });

      // 3. Automatically register a dummy mainframe directory
      const reg = await api.registerProject('./mainframe_workspace', 'Direct Mainframe Connection');
      
      // 4. Set the project in store
      setProject(reg.project_id, reg.root_path, 'Direct Mainframe Connection');

      // 5. Navigate straight to IDE
      navigate({ to: '/ide' });
    } catch (err: any) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setConnecting(false);
    }
  }

  return (
    <div className="min-h-screen bg-[rgb(var(--color-background-primary))]">
      <header className="border-b border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))]/80 backdrop-blur-xl">
        <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-4">
          <div className="flex items-center gap-3">
            <ReliqLogo size={36} />
            <div>
              <p className="font-semibold text-[rgb(var(--color-foreground-primary))]">Select Workspace</p>
              <p className="text-[length:var(--font-size-sm)] text-[rgb(var(--color-foreground-muted))]">
                Choose a legacy engineering workspace or connect directly
              </p>
            </div>
          </div>
          <Link to="/settings">
            <Button variant="ghost">Settings</Button>
          </Link>
        </div>
      </header>

      <main className="mx-auto max-w-6xl px-6 py-10">
        {error && (
          <div className="mb-6 rounded-lg bg-[rgb(var(--color-accent-error))]/10 p-4 border border-[rgb(var(--color-accent-error))]/20 text-[length:var(--font-size-sm)] text-[rgb(var(--color-accent-error))]">
            {error}
          </div>
        )}

        <div className="mb-8 flex flex-wrap gap-2">
          {SUPPORTED_LANGUAGES.map((language) => (
            <Badge key={language}>{language}</Badge>
          ))}
        </div>

        <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
          {workspaces.map((workspace, index) => {
            const isLoading = loadingWorkspaceId === workspace.id;
            return (
              <motion.div
                key={workspace.id}
                initial={{ opacity: 0, y: 12 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ delay: index * 0.08 }}
              >
                <Card className="group h-full transition-shadow hover:shadow-[var(--shadow-lg)]">
                  <CardHeader>
                    <div className="mb-3 flex h-10 w-10 items-center justify-center rounded-[var(--radius-md)] bg-[rgb(var(--color-background-tertiary))] text-[rgb(var(--color-accent-primary))]">
                      <WorkspaceIcon size={20} />
                    </div>
                    <CardTitle>{workspace.name}</CardTitle>
                    <CardDescription>{workspace.description}</CardDescription>
                  </CardHeader>
                  <CardContent>
                    <Button 
                      className="w-full" 
                      variant="secondary"
                      onClick={() => handleOpenWorkspace(workspace.id, workspace.name)}
                      disabled={loadingWorkspaceId !== null || connecting}
                    >
                      {isLoading ? (
                        <>
                          <Loader2 className="animate-spin" size={16} />
                          Opening...
                        </>
                      ) : (
                        <>
                          Open Workspace
                          <ChevronRightIcon size={16} />
                        </>
                      )}
                    </Button>
                  </CardContent>
                </Card>
              </motion.div>
            );
          })}

          {/* Direct Mainframe Connection Card */}
          <motion.div
            initial={{ opacity: 0, y: 12 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: workspaces.length * 0.08 }}
          >
            <Card className="group h-full transition-shadow hover:shadow-[var(--shadow-lg)]">
              <CardHeader>
                <div className="mb-3 flex h-10 w-10 items-center justify-center rounded-[var(--radius-md)] bg-[rgb(var(--color-background-tertiary))] text-[rgb(var(--color-accent-primary))]">
                  <WorkspaceIcon size={20} />
                </div>
                <CardTitle>Direct Mainframe Connect</CardTitle>
                <CardDescription>Direct stateful connection via TN3270 / JES Spool</CardDescription>
              </CardHeader>
              <CardContent className="space-y-4">
                {!showForm ? (
                  <Button 
                    className="w-full" 
                    variant="secondary"
                    onClick={() => setShowForm(true)}
                    disabled={loadingWorkspaceId !== null}
                  >
                    Configure Connection
                    <ChevronRightIcon size={16} />
                  </Button>
                ) : (
                  <motion.div 
                    initial={{ opacity: 0, height: 0 }}
                    animate={{ opacity: 1, height: "auto" }}
                    className="space-y-3"
                  >
                    <div className="grid grid-cols-3 gap-2">
                      <div className="col-span-2 space-y-1">
                        <label className="text-[10px] text-[rgb(var(--color-foreground-muted))] uppercase tracking-wider font-mono">Host</label>
                        <input
                          type="text"
                          value={host}
                          onChange={(e) => setHost(e.target.value)}
                          className="h-9 w-full rounded-[var(--radius-md)] border border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))] px-2 text-xs text-[rgb(var(--color-foreground-primary))] placeholder:text-[rgb(var(--color-foreground-muted))]/40 outline-none focus:border-[rgb(var(--color-accent-primary))]"
                        />
                      </div>
                      <div className="space-y-1">
                        <label className="text-[10px] text-[rgb(var(--color-foreground-muted))] uppercase tracking-wider font-mono">Port</label>
                        <input
                          type="text"
                          value={port}
                          onChange={(e) => setPort(e.target.value)}
                          className="h-9 w-full rounded-[var(--radius-md)] border border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))] px-2 text-xs text-[rgb(var(--color-foreground-primary))] placeholder:text-[rgb(var(--color-foreground-muted))]/40 outline-none focus:border-[rgb(var(--color-accent-primary))]"
                        />
                      </div>
                    </div>
                    <div className="space-y-1">
                      <label className="text-[10px] text-[rgb(var(--color-foreground-muted))] uppercase tracking-wider font-mono">Username</label>
                      <input
                        type="text"
                        value={username}
                        onChange={(e) => setUsername(e.target.value)}
                        className="h-9 w-full rounded-[var(--radius-md)] border border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))] px-2 text-xs text-[rgb(var(--color-foreground-primary))] placeholder:text-[rgb(var(--color-foreground-muted))]/40 outline-none focus:border-[rgb(var(--color-accent-primary))]"
                      />
                    </div>
                    <div className="space-y-1">
                      <label className="text-[10px] text-[rgb(var(--color-foreground-muted))] uppercase tracking-wider font-mono">Password</label>
                      <input
                        type="password"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        className="h-9 w-full rounded-[var(--radius-md)] border border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))] px-2 text-xs text-[rgb(var(--color-foreground-primary))] placeholder:text-[rgb(var(--color-foreground-muted))]/40 outline-none focus:border-[rgb(var(--color-accent-primary))]"
                      />
                    </div>
                    <div className="flex gap-2 pt-2">
                      <Button
                        variant="ghost"
                        className="flex-1 text-xs"
                        onClick={() => setShowForm(false)}
                      >
                        Cancel
                      </Button>
                      <Button
                        className="flex-2 bg-[rgb(var(--color-accent-primary))] text-[rgb(var(--color-foreground-on-accent))] hover:bg-[rgb(var(--color-accent-primary))]/80 text-xs flex items-center justify-center gap-1.5"
                        onClick={handleMainframeConnect}
                        disabled={connecting}
                      >
                        {connecting ? (
                          <>
                            <Loader2 className="animate-spin" size={12} />
                            Connecting...
                          </>
                        ) : (
                          "Connect"
                        )}
                      </Button>
                    </div>
                  </motion.div>
                )}
              </CardContent>
            </Card>
          </motion.div>

        </div>
      </main>
    </div>
  );
}
