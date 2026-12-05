import { HeadContent, Link, Outlet, createRootRouteWithContext } from '@tanstack/solid-router'

import type { RouterContext } from '../router'

export const Route = createRootRouteWithContext<RouterContext>()({
  head: () => ({ meta: [{ title: 'flexipa' }] }),
  component: () => (
    <>
      <HeadContent />
      <nav class="site-nav">
        <Link to="/">Home</Link>
        <Link to="/users">Users</Link>
      </nav>
      <Outlet />
    </>
  ),
  notFoundComponent: () => (
    <main>
      <h1>Page Not Found</h1>
    </main>
  ),
})
