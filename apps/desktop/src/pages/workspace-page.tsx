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

  async function handleOpenWorkspace(workspaceId: string, workspaceName: string) {
    setError(null);
    setLoadingWorkspaceId(workspaceId);
    try {
      // 1. Wait for backend uvicorn server (up to 5s)
      const ok = await waitForBackend(10, 500);
      setBackendReady(ok);
      if (!ok) {
        throw new Error("Local legacy analysis backend is offline. Please make sure uvicorn is running on port 8787.");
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

  return (
    <div className="min-h-screen bg-[rgb(var(--color-background-primary))]">
      <header className="border-b border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))]/80 backdrop-blur-xl">
        <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-4">
          <div className="flex items-center gap-3">
            <ReliqLogo size={36} />
            <div>
              <p className="font-semibold text-[rgb(var(--color-foreground-primary))]">Select Workspace</p>
              <p className="text-[length:var(--font-size-sm)] text-[rgb(var(--color-foreground-muted))]">
                Choose a legacy engineering workspace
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
                      disabled={loadingWorkspaceId !== null}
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
        </div>
      </main>
    </div>
  );
}
