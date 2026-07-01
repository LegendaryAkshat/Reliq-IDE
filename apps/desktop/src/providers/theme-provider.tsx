import { useEffect } from 'react';

import { applyTheme } from '@/lib/theme';
import { useSettingsStore } from '@/stores/settingsStore';

/**
 * IDE theme (graphite-dark / graphite-light) — matches AI_Code_Analyzer.
 * Does not override with @reliq/theme enterprise tokens on IDE routes.
 */
export function ThemeProvider({ children }: { children: React.ReactNode }) {
  const theme = useSettingsStore((s) => s.theme);

  useEffect(() => {
    applyTheme(theme);
  }, [theme]);

  return <>{children}</>;
}
