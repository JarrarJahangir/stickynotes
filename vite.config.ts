import { resolve } from 'node:path'
import { defineConfig } from 'vite'

export default defineConfig({
  server: { port: 1420, strictPort: true },
  build: { rollupOptions: { input: { note: resolve(import.meta.dirname, 'note.html') } } },
})
