export function TerminalPanel() {
  return (
    <div className="h-[calc(100%-2.25rem)] overflow-auto p-3 font-[family-name:var(--font-family-mono)] text-[length:var(--font-size-sm)] text-[rgb(var(--color-accent-success))]">
      <p>RELIQ Terminal Shell — Phase 0</p>
      <p className="text-[rgb(var(--color-foreground-muted))]">
        TN3270 connectivity and xterm.js integration will be enabled in Phase 1.
      </p>
      <p className="mt-2 text-[rgb(var(--color-foreground-secondary))]">
        <span className="text-[rgb(var(--color-accent-primary))]">reliq&gt;</span> await connection.ready()
      </p>
    </div>
  );
}
