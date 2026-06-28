import { getResolvedTheme } from '@reliq/theme';
import { useEffect } from 'react';

import { useThemeStore } from '@/stores';

export function ThemeProvider({ children }: { children: React.ReactNode }) {
  const mode = useThemeStore((state) => state.mode);

  useEffect(() => {
    const resolved = getResolvedTheme(mode);
    document.documentElement.setAttribute('data-theme', resolved);
  }, [mode]);

  return <>{children}</>;
}
