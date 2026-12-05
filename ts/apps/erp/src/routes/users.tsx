import { Outlet, createFileRoute } from '@tanstack/solid-router'

export const Route = createFileRoute('/users')({
  head: () => ({ meta: [{ title: 'Users - flexipa' }] }),
  component: UsersLayout,
})

function UsersLayout() {
  return (
    <main>
      <h1>Users</h1>
      <p>User list will load from Axum once the API client is generated.</p>
      <Outlet />
    </main>
  )
}
