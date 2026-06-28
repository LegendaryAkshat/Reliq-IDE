import type { HTMLAttributes } from 'react';

import { cn } from '../utils/cn';

export function Badge({ className, ...props }: HTMLAttributes<HTMLSpanElement>) {
  return (
    <span
      className={cn(
        'inline-flex items-center rounded-[var(--radius-full)] border border-[rgb(var(--color-border-default))] bg-[rgb(var(--color-background-tertiary))] px-2.5 py-0.5 text-[length:var(--font-size-xs)] font-medium text-[rgb(var(--color-foreground-secondary))]',
        className,
      )}
      {...props}
    />
  );
}
