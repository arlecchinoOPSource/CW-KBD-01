import { readFileSync } from 'node:fs';
import { defineConfig } from 'vite';

// The page markup and styles stay single-sourced in viewer/base.html. #3 replaces them with the device-only interface.
const base = new URL('../viewer/base.html', import.meta.url);

export default defineConfig({
  clearScreen: false,
  plugins: [{
    name: 'cw-base-html',
    transformIndexHtml: {
      order: 'pre',
      handler: () => readFileSync(base, 'utf8')
        .replace('<script>DATA</script><script>CODE</script>', '<script type="module" src="/src/main.ts"></script>'),
    },
  }],
  // viewer/ imports three; resolve it from this workspace so there is one copy.
  resolve: { dedupe: ['three'] },
  server: {
    host: 'localhost', port: 1430, strictPort: true,
    fs: { allow: ['..'] },
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: { target: ['es2022', 'safari15'], chunkSizeWarningLimit: 800 },
});
