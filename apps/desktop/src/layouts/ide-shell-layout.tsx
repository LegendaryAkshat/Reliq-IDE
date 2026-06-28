import { ReliqLogoIcon, SettingsIcon, TerminalIcon } from '@reliq/icons';
import { APPLICATION_NAME } from '@reliq/shared';
import { Button } from '@reliq/ui';
import { Link } from '@tanstack/react-router';
import type { ReactNode } from 'react';

interface IdeShellLayoutProps {
  explorer: ReactNode;
  editor: ReactNode;
  terminal: ReactNode;
}

export function IdeShellLayout({ explorer, editor, terminal }: IdeShellLayoutProps) {
  return (
    <div className="flex h-screen flex-col bg-[rgb(var(--color-background-primary))]">
      <header className="flex h-12 shrink-0 items-center justify-between border-b border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))] px-4">
        <div className="flex items-center gap-3">
          <div className="flex h-8 w-8 items-center justify-center rounded-[var(--radius-md)] brand-gradient text-white">
            <ReliqLogoIcon size={16} />
          </div>
          <span className="font-semibold text-[rgb(var(--color-foreground-primary))]">{APPLICATION_NAME}</span>
          <span className="text-[length:var(--font-size-sm)] text-[rgb(var(--color-foreground-muted))]">
            Mainframe Modernization
          </span>
        </div>
        <div className="flex items-center gap-2">
          <Link to="/about">
            <Button variant="ghost" size="sm">
              About
            </Button>
          </Link>
          <Link to="/settings">
            <Button variant="ghost" size="sm">
              <SettingsIcon size={16} />
              Settings
            </Button>
          </Link>
        </div>
      </header>

      <div className="flex min-h-0 flex-1">
        <aside className="w-64 shrink-0 border-r border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))]">
          {explorer}
        </aside>
        <main className="flex min-w-0 flex-1 flex-col">
          <section className="min-h-0 flex-1">{editor}</section>
          <section className="h-48 shrink-0 border-t border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))]">
            <div className="flex h-9 items-center gap-2 border-b border-[rgb(var(--color-border-default))] px-3 text-[length:var(--font-size-sm)] text-[rgb(var(--color-foreground-secondary))]">
              <TerminalIcon size={14} />
              Terminal
            </div>
            {terminal}
          </section>
        </main>
        <aside className="hidden w-72 shrink-0 border-l border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-secondary))] xl:block">
          <div className="border-b border-[rgb(var(--color-border-default))] p-4">
            <h2 className="text-[length:var(--font-size-sm)] font-semibold">AI Assistant</h2>
            <p className="mt-1 text-[length:var(--font-size-xs)] text-[rgb(var(--color-foreground-muted))]">
              AI capabilities will be available in Phase 1.
            </p>
          </div>
          <div className="p-4 text-[length:var(--font-size-sm)] text-[rgb(var(--color-foreground-muted))]">
            Dependency graph, business rule extraction, and code generation panels will appear here.
          </div>
        </aside>
      </div>
    </div>
  );
}
