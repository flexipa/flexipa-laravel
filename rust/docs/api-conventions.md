# Flexipa API conventions

## Hosts

| Surface | Host | Notes |
| --- | --- | --- |
| Solid SPA | `app.domain` (or apex) | `ts/apps/erp` |
| API | `api.domain` | `rust/bins/api` (`flexipa_api`) |

Local stand-in for the API host: `http://localhost:8000`.

## Versioning

Paths on the API host are versioned as `/v1/...` (not `/api/v1` on a shared origin).

Examples:

- `GET https://api.domain/live` (liveness — stateless JSON)
- `GET https://api.domain/ready` (readiness — dependency checks)
- `GET https://api.domain/openapi.json`
- `GET https://api.domain/docs`

## Verbs (only three)

Use exactly three HTTP methods. Do **not** use `PUT`, `PATCH`, or `DELETE`.

| Method | Use for | Safe / idempotent | Body |
| --- | --- | --- | --- |
| `GET` | Fetch a representation (simple reads, no body) | yes / yes | no |
| `QUERY` | Search / filter / report-style reads (RFC 10008) | yes / yes | yes |
| `POST` | Mutations and any side-effecting work (create, update, delete, actions) | no / no | yes |

Examples:

- `GET /v1/products/{id}`
- `QUERY /v1/products/search` — complex filters in the JSON body
- `POST /v1/products` — create
- `POST /v1/products/{id}/update` — update
- `POST /v1/products/{id}/delete` — delete
- `POST /v1/orders/{id}/release` — domain action / side effect

### QUERY (RFC 10008)

```http
QUERY /v1/products/search HTTP/1.1
Host: api.domain
Content-Type: application/json
Accept: application/json

{ "q": "bolt", "warehouse_id": "wh_1", "limit": 50 }
```

Laravel for Rust / released Axum do not yet expose first-class QUERY routing; document endpoints as QUERY in OpenAPI and implement when the stack supports it (`flexipa_foundation::query_method`).

## Response envelope

Versioned `/v1` **success** responses use a stable envelope (`flexipa_foundation::ApiResponse`):

```json
{ "success": true, "data": { } }
```

**Errors** use [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457) Problem Details (`application/problem+json`, `flexipa_foundation::ProblemDetails`):

```json
{
  "type": "about:blank",
  "title": "Not Found",
  "status": 404,
  "detail": "Not Found",
  "instance": "/v1/products/42"
}
```

Validation (`422`) keeps Laravel's field map as an extension member:

```json
{
  "type": "about:blank",
  "title": "Unprocessable Content",
  "status": 422,
  "detail": "The email field is required.",
  "instance": "/v1/…",
  "errors": { "email": ["The email field is required."] }
}
```

Unversioned probes use plain JSON (no `ApiResponse` envelope). Prefer these over Laravel’s HTML `/up`:

| Path | Role | Checks |
| --- | --- | --- |
| `GET /live` | Liveness | Process only |
| `GET /ready` | Readiness | Database (extend as needed); `503` + Problem Details when a check fails |

## Lucid Multifunction + crates

Services are manufacturing bounded contexts (`system`, later `inventory`, `sales`, `purchasing`), not Api/Admin/Web facets.

| Path | Crate |
| --- | --- |
| `bins/api` | package `flexipa_api` / lib `app` (Laravel constraint) |
| `crates/foundation` | `flexipa_foundation` (ApiResponse, ProblemDetails, QUERY notes) |
| `crates/lucid` | package `laravel-lucid-rust` / lib `lucid_rust` (Feature / Operation / Job) |
| `crates/system` | `flexipa_system` |
| `crates/<bc>` | `flexipa_<bc>` |

Handlers: validate → `lucid_rust::serve(Feature)` → Flexipa JSON envelope (not Lucid `RespondWithJson`). Keep Multifunction BC crates; do not adopt Lucid micro/monolith service folders.

Split a BC into its own crate when it is large enough to hurt incremental compile times.
