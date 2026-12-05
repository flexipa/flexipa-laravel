# Flexipa API (Laravel for Rust)

API-only Laravel for Rust binary for the Flexipa manufacturing ERP. The Solid SPA lives separately (`ts/apps/erp`) and calls this host (`api.domain`, paths under `/v1`).

## Crate naming

| Path | Cargo crate | Import |
| --- | --- | --- |
| `rust/bins/api` | package `flexipa_api`, **lib `app`** | `app::...` (Laravel requires lib name `app`) |
| `rust/crates/foundation` | `flexipa_foundation` | `flexipa_foundation::...` |
| `rust/crates/lucid` | package `laravel-lucid-rust`, lib `lucid_rust` | `lucid_rust::...` |
| `rust/crates/system` | `flexipa_system` | `flexipa_system::...` |

## Layout

- `src/app.rs` — `Application::configure()`: `/v1` API prefix, docs routes (no web/Inertia; no Laravel `/up`).
- Probes: `GET /live` (liveness), `GET /ready` (readiness) — JSON in `flexipa_system`.
- `src/routes/api.rs` — versioned API routes (mounted at `/v1`).
- `src/routes/docs.rs` — `/openapi.json` and `/docs` (Scalar).
- `src/openapi.rs` — utoipa `ApiDoc`.
- Lucid Multifunction BCs live in workspace crates (`flexipa_system`, later inventory/sales/…).
- Shared primitives: `flexipa_foundation` (ApiResponse, ProblemDetails / RFC 9457, QUERY notes).
- Lucid runtime: vendored `laravel-lucid-rust` → import as `lucid_rust` (Laravel 0.2 port; keep Flexipa BC layout, not Lucid micro/monolith scaffolds).
- JSON errors are rewritten to `application/problem+json` in `src/http/problem.rs`.

## Commands

- Dev server: `cargo run -p flexipa_api` or `laravel dev` from `bins/api`
- Tests: `cargo test -p flexipa_api`
- Routes: `cargo run -p flexipa_api -- route:list`
- Lint: `cargo clippy --workspace --all-targets`
- Format: `cargo fmt --all`

## Conventions

- Read installed `laravel-rust` docs via `.agents/skills/writing-laravel-rust-apps` before guessing APIs.
- Handlers stay thin: validate → `serve(Feature)` → JSON envelope (`ApiResponse` / Problem Details — not Lucid `RespondWithJson`).
- Host split: SPA on `app.domain`, API on `api.domain` with `/v1/...` (not `/api/v1`).
- Only three verbs: **GET** (read), **QUERY** (search/filter with body), **POST** (mutations / side effects). No PUT/PATCH/DELETE. See `rust/docs/api-conventions.md`.
- Split bounded contexts into `crates/<bc>` (`flexipa_<bc>`) as they grow to keep compile times down.

## Skills

Load under `.agents/skills/` as needed (`writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `testing-laravel-rust-apps`, `upgrading-laravel-rust`).

## Lucid

Use workspace crate `laravel-lucid-rust` (lib `lucid_rust`) for Feature / Operation / Job units: `serve` / `run`. It is a vendored Laravel 0.2–compatible port under `crates/lucid`. Do not restructure the API into Lucid micro/monolith service folders; keep Multifunction BC crates. Prefer Flexipa envelopes over Lucid HTTP response jobs.
