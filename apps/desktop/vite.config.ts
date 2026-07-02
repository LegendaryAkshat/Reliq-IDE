import path from 'node:path';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [
    react({
      // Skip react-refresh Babel pass in production builds.
      babel: process.env.NODE_ENV === 'development' ? undefined : false,
    }),
    tailwindcss(),
  ],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
      '@reliq/types': path.resolve(__dirname, '../../packages/types/src/index.ts'),
      '@reliq/shared': path.resolve(__dirname, '../../packages/shared/src/index.ts'),
      '@reliq/theme/tokens.css': path.resolve(__dirname, '../../packages/theme/src/tokens.css'),
      '@reliq/theme': path.resolve(__dirname, '../../packages/theme/src/index.ts'),
      '@reliq/icons': path.resolve(__dirname, '../../packages/icons/src/index.tsx'),
      '@reliq/ui': path.resolve(__dirname, '../../packages/ui/src/index.ts'),
    },
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host ?? false,
    hmr: host
      ? {
          protocol: 'ws',
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },
  envPrefix: ['VITE_', 'TAURI_ENV_*'],
  build: {
    target: process.env.TAURI_ENV_PLATFORM === 'windows' ? 'chrome105' : 'safari13',
    minify: process.env.TAURI_ENV_DEBUG ? false : 'esbuild',
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
    reportCompressedSize: false,
    chunkSizeWarningLimit: 1200,
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (!id.includes('node_modules')) return;
          if (id.includes('monaco-editor') || id.includes('@monaco-editor')) return 'monaco';
          if (id.includes('xterm')) return 'xterm';
          if (id.includes('@xyflow') || id.includes('d3-') || id.includes('dagre') || id.includes('elkjs')) {
            return 'graph';
          }
          if (id.includes('react-dom') || id.includes('/react/')) return 'react';
        },
      },
    },
  },
});
