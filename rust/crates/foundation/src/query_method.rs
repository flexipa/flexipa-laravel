//! HTTP QUERY method conventions (RFC 10008).
//!
//! Flexipa allows only three verbs: GET (simple reads), QUERY (search/filter
//! with a body), and POST (mutations / side effects). No PUT/PATCH/DELETE.
//!
//! Example:
//!
//! ```http
//! QUERY /v1/products/search HTTP/1.1
//! Host: api.domain
//! Content-Type: application/json
//!
//! { "q": "bolt", "warehouse_id": "…" }
//! ```
//!
//! QUERY is safe and idempotent but carries a body (unlike GET). Laravel for
//! Rust's router and released Axum do not yet expose first-class `query`
//! helpers (Axum support is merged for 0.9). Do not register live QUERY
//! routes until that lands; document endpoints with OpenAPI as QUERY and
//! implement them when the stack supports it.
//!
//! See `rust/docs/api-conventions.md`.

/// Placeholder for a future Axum/Laravel QUERY route registration helper.
pub fn query_routes_supported() -> bool {
    false
}
