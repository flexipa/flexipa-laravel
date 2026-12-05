# erp

flexipa’s Solid SPA shell. No backend client yet — wire
[Hey API](https://heyapi.dev/) from OpenAPI when ready.

## Stack

| Piece                            | Role                                       |
| -------------------------------- | ------------------------------------------ |
| Solid 2 + `@solidjs/vite-plugin` | SPA (`ssr: false`, no server functions)    |
| TanStack Router                  | File routes under `src/routes`             |
| TanStack Query                   | Client cache (ready for API queries later) |
| Hey API (later)                  | Generated TypeScript client from OpenAPI   |

## Layout

```
src/
  App.tsx        QueryClient + RouterProvider
  Document.tsx   HTML shell
  router.tsx     createRouter factory
  routes/        File routes (placeholders for users)
  lib/queries.ts QueryClient factory
env.ts           Client env (`VITE_*`)
```

## Env

```bash
cp .env.example .env   # optional — defaults work
```

## Scripts

From `ts/`:

```bash
pnpm install
pnpm --filter erp dev      # http://localhost:3000
pnpm --filter erp build    # dist/client
pnpm --filter erp start    # vite preview
pnpm lint
pnpm fmt
```

## Next

1. Generate a Hey API client once the API OpenAPI spec is available.
2. Add `queryOptions` in `lib/queries.ts` and hook routes up.
