# flexipa_api

Laravel for Rust API binary for Flexipa ERP.

- Host: `api.domain` (local: `http://localhost:8000`)
- Version prefix: `/v1`
- Docs: `/docs` (Scalar), `/openapi.json`
- Liveness: `GET /live` (stateless JSON)
- Readiness: `GET /ready` (JSON; checks database)

Laravel loads `.env` from the **process working directory**. Run from this folder (or via Moon, which does that for you):

```bash
cd rust/bins/api
cp .env.example .env
cargo run -p flexipa_api -- key:generate   # if APP_KEY empty
cargo run -p flexipa_api
```

Or from the monorepo root:

```bash
moon run api:dev
moon run api:test
moon run api:check
```

Package name: `flexipa_api`. Library crate name must stay **`app`** (Laravel `#[laravel::test]` / discovery). Binary: `api`.
