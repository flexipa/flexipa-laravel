import { createFileRoute } from '@tanstack/solid-router'

import logo from '../logo.svg'

export const Route = createFileRoute('/')({
  head: () => ({ meta: [{ title: 'Home - flexipa' }] }),
  component: Home,
})

function Home() {
  return (
    <main>
      <img src={logo} class="logo" alt="flexipa logo" />
      <h1>flexipa</h1>
      <p>ERP frontend shell. API wiring comes later (Hey API + Axum).</p>
    </main>
  )
}
