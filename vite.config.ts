import { resolve } from 'node:path'
import { defineConfig } from 'vite'

const page = (name: string) => resolve(import.meta.dirname, `${name}.html`)

export default defineConfig({
  server: { port: 1420, strictPort: true },
  build: {
    // The security policy refuses fonts inlined as data: URLs.
    assetsInlineLimit: 0,
    rollupOptions: { input: { note: page('note'), stack: page('stack'), quickadd: page('quickadd') } },
  },
})
