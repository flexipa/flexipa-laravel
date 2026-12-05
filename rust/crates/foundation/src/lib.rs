//! Shared API primitives for Flexipa bounded-context crates.
//!
//! Lucid units live in `lucid_rust` (`laravel-lucid-rust` workspace crate).

pub mod api_response;
pub mod problem;
pub mod query_method;

pub use api_response::ApiResponse;
pub use problem::{PROBLEM_JSON, ProblemDetails};
