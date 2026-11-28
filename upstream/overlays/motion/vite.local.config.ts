import { defineConfig } from 'vite';
import path from 'node:path';
export default defineConfig({
  root: path.resolve(import.meta.dirname, 'app'),
  server: { host: '127.0.0.1', port: 5180, strictPort: true },
  preview: { host: '127.0.0.1', port: 5180, strictPort: true },
  build: { outDir: '../local-dist', emptyOutDir: true, chunkSizeWarningLimit: 2500 },
});
