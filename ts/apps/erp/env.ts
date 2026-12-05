import * as v from 'valibot'

// Typed env (probed by @solidjs/vite-plugin). Client vars use the VITE_
// prefix and are baked at build time — never put secrets here.
export default {
  server: {},
  client: {
    VITE_APP_NAME: v.optional(v.pipe(v.string(), v.minLength(1)), 'flexipa'),
  },
}
