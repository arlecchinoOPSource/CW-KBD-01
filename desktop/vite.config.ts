import { defineConfig } from 'vite';

export default defineConfig({
  clearScreen: false,
  // viewer/ imports three; resolve it from this workspace so there is one copy.
  resolve: { dedupe: ['three'] },
  server: {
    host: 'localhost', port: 1430, strictPort: true,
    fs: { allow: ['..'] },
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: { target: ['es2022', 'safari15'], chunkSizeWarningLimit: 800 },
});
