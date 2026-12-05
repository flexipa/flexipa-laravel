// Query client factory. Wire queryOptions here when Hey API / Axum is ready.
import { QueryClient } from '@tanstack/solid-query'

export function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        staleTime: 30_000,
      },
    },
  })
}
