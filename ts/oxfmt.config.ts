import { defineConfig } from 'oxfmt'

export default defineConfig({
  printWidth: 100,
  tabWidth: 2,
  useTabs: false,
  semi: false,
  singleQuote: true,
  trailingComma: 'all',
  endOfLine: 'lf',
  insertFinalNewline: true,
  ignorePatterns: [
    '**/dist/**',
    '**/node_modules/**',
    'pnpm-lock.yaml',
    '**/*.gen.ts',
    '**/*.gen.*',
    '**/solid-env.d.ts',
    '**/.output/**',
    '**/.nitro/**',
    '**/.tanstack/**',
    '**/.vinxi/**',
  ],
})
