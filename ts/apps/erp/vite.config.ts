import { tanstackRouter } from '@tanstack/router-plugin/vite'
import { defineConfig } from 'vitest/config'
import solid from '@solidjs/vite-plugin'

export default defineConfig({
  // Pure SPA: shell + client render. Domain data is fetched from Axum in the
  // browser (src/api). No Solid server functions / Node BFF.
  plugins: [
    tanstackRouter({ target: 'solid', autoCodeSplitting: true }),
    solid({
      start: {
        // Typed env from ./env.ts. No nodeServer — build is dist/client only.
      },
      ssr: false,
      serverFunctions: false,
      diagnostics: true,
    }),
  ],
  server: {
    port: 3000,
  },
  test: {
    globals: false,
    environment: 'jsdom',
    setupFiles: ['./vitest-setup.ts'],
    include: ['src/**/*.test.tsx'],
    passWithNoTests: true,
  },
  build: {
    target: 'esnext',
    assetsInlineLimit: 0,
  },
})
