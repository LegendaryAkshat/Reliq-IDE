import '@reliq/theme/tokens.css';
import '@/styles/globals.css';

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { applyTheme } from '@/lib/theme';
import { AppProviders } from '@/providers/app-providers';
import { loadSettings } from '@/stores/settingsStore';

applyTheme(loadSettings().theme);

const rootElement = document.getElementById('root');

if (!rootElement) {
  throw new Error('Root element not found');
}

createRoot(rootElement).render(
  <StrictMode>
    <AppProviders />
  </StrictMode>,
);
