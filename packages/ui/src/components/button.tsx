import { Slot } from '@radix-ui/react-slot';
import { cva, type VariantProps } from 'class-variance-authority';
import type { ButtonHTMLAttributes } from 'react';

import { cn } from '../utils/cn';

const buttonVariants = cva(
  'inline-flex items-center justify-center gap-2 rounded-[var(--radius-md)] font-medium transition-all duration-[var(--animation-duration-fast)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[rgb(var(--color-border-focus))] disabled:pointer-events-none disabled:opacity-50',
  {
    variants: {
      variant: {
        primary:
          'bg-[rgb(var(--color-accent-primary))] text-[rgb(var(--color-foreground-inverse))] hover:bg-[rgb(var(--color-accent-primary-hover))] shadow-[var(--shadow-sm)]',
        secondary:
          'bg-[rgb(var(--color-background-tertiary))] text-[rgb(var(--color-foreground-primary))] border border-[rgb(var(--color-border-default))] hover:bg-[rgb(var(--color-background-secondary))]',
        ghost:
          'text-[rgb(var(--color-foreground-secondary))] hover:bg-[rgb(var(--color-background-tertiary))] hover:text-[rgb(var(--color-foreground-primary))]',
      },
      size: {
        sm: 'h-8 px-3 text-[length:var(--font-size-sm)]',
        md: 'h-10 px-4 text-[length:var(--font-size-sm)]',
        lg: 'h-12 px-6 text-[length:var(--font-size-base)]',
      },
    },
    defaultVariants: {
      variant: 'primary',
      size: 'md',
    },
  },
);

export interface ButtonProps
  extends ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {
  asChild?: boolean;
}

export function Button({
  className,
  variant,
  size,
  asChild = false,
  ...props
}: ButtonProps) {
  const Comp = asChild ? Slot : 'button';
  return <Comp className={cn(buttonVariants({ variant, size, className }))} {...props} />;
}
