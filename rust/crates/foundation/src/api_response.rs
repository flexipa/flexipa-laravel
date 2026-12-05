use serde::Serialize;
use utoipa::ToSchema;

/// Consistent JSON envelope for successful `/v1` API responses.
///
/// Errors use RFC 9457 [`crate::ProblemDetails`] instead of a mirrored failure envelope.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[schema(as = ApiResponse)]
pub struct ApiResponse<T: ToSchema> {
    pub success: bool,
    pub data: T,
}

impl<T: ToSchema + Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data,
        }
    }
}
