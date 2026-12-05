//! [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457) Problem Details for HTTP APIs.

use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;

/// Media type for RFC 9457 problem documents.
pub const PROBLEM_JSON: &str = "application/problem+json";

/// RFC 9457 problem document (`application/problem+json`).
///
/// Validation failures may include the Laravel-shaped `errors` extension member
/// (field → messages). Debug-only Laravel fields (`error`, `file`, `line`, `causes`)
/// are preserved under [`Self::extensions`] when present.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ProblemDetails {
    /// Problem type URI. `about:blank` when no more specific type is defined.
    #[serde(rename = "type")]
    #[schema(example = "about:blank")]
    pub type_: String,

    /// Short, human-readable summary (usually the HTTP reason phrase).
    pub title: String,

    /// HTTP status code for this occurrence.
    pub status: u16,

    /// Human-readable explanation specific to this occurrence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,

    /// URI reference that identifies this specific occurrence (e.g. request path).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,

    /// Extension: field validation messages (Laravel `InvalidInput` shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Map<String, Value>>,

    /// Additional extension members (debug metadata, domain-specific fields).
    #[serde(flatten)]
    #[schema(ignore)]
    pub extensions: Map<String, Value>,
}

impl ProblemDetails {
    /// Build a problem from Laravel's default JSON error body (`message` / `errors`).
    pub fn from_laravel_json(
        status: u16,
        title: impl Into<String>,
        body: &Value,
        instance: Option<String>,
    ) -> Self {
        let detail = body
            .get("message")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);

        let errors = body.get("errors").and_then(Value::as_object).cloned();

        let mut extensions = Map::new();
        if let Some(object) = body.as_object() {
            for (key, value) in object {
                if key == "message" || key == "errors" {
                    continue;
                }
                extensions.insert(key.clone(), value.clone());
            }
        }

        Self {
            type_: "about:blank".to_owned(),
            title: title.into(),
            status,
            detail,
            instance,
            errors,
            extensions,
        }
    }
}
