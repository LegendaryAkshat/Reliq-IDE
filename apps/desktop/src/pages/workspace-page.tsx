import { ChevronRightIcon, ReliqLogoIcon, WorkspaceIcon } from '@reliq/icons';
import { SUPPORTED_LANGUAGES } from '@reliq/shared';
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle } from '@reliq/ui';
import { Link } from '@tanstack/react-router';
import { motion } from 'framer-motion';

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
  return (
    <div className="min-h-screen bg-[rgb(var(--color-background-primary))]">
      <header className="border-b border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))]/80 backdrop-blur-xl">
        <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-4">
          <div className="flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-[var(--radius-md)] brand-gradient text-white">
              <ReliqLogoIcon size={20} />
            </div>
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
        <div className="mb-8 flex flex-wrap gap-2">
          {SUPPORTED_LANGUAGES.map((language) => (
            <Badge key={language}>{language}</Badge>
          ))}
        </div>

        <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
          {workspaces.map((workspace, index) => (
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
                  <Link to="/ide">
                    <Button className="w-full" variant="secondary">
                      Open Workspace
                      <ChevronRightIcon size={16} />
                    </Button>
                  </Link>
                </CardContent>
              </Card>
            </motion.div>
          ))}
        </div>
      </main>
    </div>
  );
}
