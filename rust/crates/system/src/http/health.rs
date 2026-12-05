use laravel::prelude::*;
use lucid_rust::serve;

use crate::features::health_check::{LiveCheck, LiveStatus, ReadyCheck, ReadyStatus};

/// Liveness probe (no dependency checks).
#[utoipa::path(
    get,
    path = "/live",
    tag = "system",
    responses(
        (
            status = 200,
            description = "Alive",
            body = LiveStatus,
            example = json!({
                "status": "ok",
                "service": "flexipa_api"
            })
        )
    )
)]
pub async fn live() -> Json<LiveStatus> {
    Json(serve(LiveCheck).await)
}

/// Readiness probe (includes database).
#[utoipa::path(
    get,
    path = "/ready",
    tag = "system",
    responses(
        (
            status = 200,
            description = "Ready",
            body = ReadyStatus,
            example = json!({
                "status": "ready",
                "service": "flexipa_api",
                "database": "ok"
            })
        ),
        (
            status = 503,
            description = "Not ready",
            body = flexipa_foundation::ProblemDetails,
            example = json!({
                "type": "about:blank",
                "title": "Service Unavailable",
                "status": 503,
                "detail": "Database unavailable",
                "instance": "/ready"
            })
        )
    )
)]
pub async fn ready() -> laravel::Result<Json<ReadyStatus>> {
    Ok(Json(serve(ReadyCheck).await?))
}
