const explorerItems = [
  { name: 'src', type: 'folder' as const, children: ['PAYMENT.cbl', 'PAYMENT.jcl', 'CICSMAP.cpy'] },
  { name: 'jcl', type: 'folder' as const, children: ['BATCH001.jcl', 'BATCH002.jcl'] },
  { name: 'copybooks', type: 'folder' as const, children: ['ACCTREC.cpy', 'CUSTDATA.cpy'] },
];

export function ExplorerPanel() {
  return (
    <div className="p-3">
      <h2 className="mb-3 px-2 text-[length:var(--font-size-xs)] font-semibold uppercase tracking-wider text-[rgb(var(--color-foreground-muted))]">
        Explorer
      </h2>
      <ul className="space-y-1 text-[length:var(--font-size-sm)]">
        {explorerItems.map((item) => (
          <li key={item.name}>
            <div className="rounded-[var(--radius-sm)] px-2 py-1.5 font-medium text-[rgb(var(--color-foreground-primary))]">
              {item.name}
            </div>
            <ul className="ml-3 border-l border-[rgb(var(--color-border-default))] pl-2">
              {item.children.map((child) => (
                <li
                  key={child}
                  className="cursor-default rounded-[var(--radius-sm)] px-2 py-1 text-[rgb(var(--color-foreground-secondary))] hover:bg-[rgb(var(--color-background-tertiary))]"
                >
                  {child}
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ul>
    </div>
  );
}
