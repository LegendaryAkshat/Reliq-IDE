export type ThemeName = 'light' | 'dark' | 'enterprise';

export const spacing = {
  1: 'var(--spacing-1)',
  2: 'var(--spacing-2)',
  3: 'var(--spacing-3)',
  4: 'var(--spacing-4)',
  5: 'var(--spacing-5)',
  6: 'var(--spacing-6)',
  8: 'var(--spacing-8)',
  10: 'var(--spacing-10)',
  12: 'var(--spacing-12)',
  16: 'var(--spacing-16)',
} as const;

export const TIMING = {
  fast: 'var(--animation-duration-fast)',
  normal: 'var(--animation-duration-normal)',
  slow: 'var(--animation-duration-slow)',
  easing: 'var(--animation-easing-default)',
  bounce: 'var(--animation-easing-bounce)',
} as const;

export const radius = {
  sm: 'var(--radius-sm)',
  md: 'var(--radius-md)',
  lg: 'var(--radius-lg)',
  xl: 'var(--radius-xl)',
  full: 'var(--radius-full)',
} as const;

export const shadows = {
  sm: 'var(--shadow-sm)',
  md: 'var(--shadow-md)',
  lg: 'var(--shadow-lg)',
  xl: 'var(--shadow-xl)',
} as const;

export const typography = {
  fontSans: 'var(--font-family-sans)',
  fontMono: 'var(--font-family-mono)',
  sizeXs: 'var(--font-size-xs)',
  sizeSm: 'var(--font-size-sm)',
  sizeBase: 'var(--font-size-base)',
  sizeLg: 'var(--font-size-lg)',
  sizeXl: 'var(--font-size-xl)',
  size2xl: 'var(--font-size-2xl)',
  size3xl: 'var(--font-size-3xl)',
  size4xl: 'var(--font-size-4xl)',
} as const;

export function applyTheme(theme: ThemeName): void {
  document.documentElement.setAttribute('data-theme', theme);
}

export function getResolvedTheme(mode: 'light' | 'dark' | 'system'): ThemeName {
  if (mode === 'system') {
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    return prefersDark ? 'dark' : 'light';
  }
  return mode;
}
