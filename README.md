# flexipa

flexipa is an ERP for running day-to-day business operations — inventory, sales, purchasing, and related back-office workflows — from a single app.

## Moon

Tasks are project-first (`project:task`). Prefer moon for app workflows; pnpm
scripts in `ts/` stay native (`oxlint`, `oxfmt`).

```bash
moon run erp:dev
moon run erp:check    # lint + test + build
moon run erp:build
moon run ts:lint
moon run ts:fmt
```

```bash
moon run api:dev      # Laravel Rust API (http://127.0.0.1:8000)
moon run api:check
moon run api:test
moon run rust:check
moon run rust:clippy
```

The API binary lives under `rust/bins/api` (`flexipa_api`), served as `api.domain` with `/v1` paths. See [rust/docs/api-conventions.md](./rust/docs/api-conventions.md).


## Commits & hooks

- **Commitizen** (`.cz.toml`, `ts/.cz.toml`, `rust/.cz.toml`) — conventional commits + SemVer; packages **`ts`** and **`rust`** version independently
- **lefthook** (`lefthook.yml`) — git hooks (`commit-msg` → `cz check`; pre-commit oxfmt/oxlint + cargo fmt/clippy)

Scopes drive package changelogs: **`erp` / `ts` / `tsconfig`** → `ts/CHANGELOG.md`; **`api` / `rust`** → `rust/CHANGELOG.md`.

Install Commitizen once: `uv tool install commitizen` (or `pipx install commitizen`).

```bash
lefthook install
cz commit

# Independent SemVer (changelog includes only that workspace's scopes)
cz --config ts/.cz.toml bump --yes      # → ts/CHANGELOG.md, tags ts-v*
cz --config rust/.cz.toml bump --yes    # → rust/CHANGELOG.md, tags rust-v*
```

## License

Closed source. See [LICENSE](./LICENSE).
