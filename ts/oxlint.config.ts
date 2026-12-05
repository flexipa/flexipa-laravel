import { defineConfig } from 'oxlint'
import solid from 'eslint-plugin-solid/configs/v2'

export default defineConfig({
  categories: {
    correctness: 'error',
    suspicious: 'warn',
    perf: 'warn',
  },
  plugins: ['eslint', 'typescript', 'unicorn', 'oxc', 'import', 'jsx-a11y'],
  jsPlugins: ['eslint-plugin-solid'],
  settings: solid.settings,
  rules: {
    ...solid.rules,
    'import/no-unassigned-import': [
      'warn',
      {
        allow: ['**/*.css', 'server-only', '@testing-library/jest-dom/**'],
      },
    ],
    'no-shadow': 'off',
    'no-underscore-dangle': ['warn', { allow: ['_serverResult'] }],
  },

  env: {
    browser: true,
    node: true,
  },
  ignorePatterns: ['**/dist/**', '**/node_modules/**', '**/*.gen.*'],
  overrides: [
    {
      files: ['**/*.{test,spec}.{ts,tsx}'],
      rules: {
        'no-await-in-loop': 'off',
      },
    },
  ],
})
