import { createFileRoute } from '@tanstack/solid-router'

export const Route = createFileRoute('/users/$id')({
  head: ({ params }) => ({
    meta: [{ title: `User ${params.id} - flexipa` }],
  }),
  component: UserPage,
})

function UserPage() {
  const params = Route.useParams()

  return (
    <section>
      <h2>User {params().id}</h2>
      <p>Detail view placeholder — wire via Hey API later.</p>
    </section>
  )
}
