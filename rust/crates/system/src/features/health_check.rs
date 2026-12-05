use lucid_rust::{Feature, Unit};
use serde::Serialize;
use utoipa::ToSchema;

const SERVICE: &str = "flexipa_api";

/// Stateless liveness payload — process is up; no dependency checks.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LiveStatus {
    pub status: &'static str,
    pub service: &'static str,
}

/// Readiness payload — dependencies the process needs before taking traffic.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ReadyStatus {
    pub status: &'static str,
    pub service: &'static str,
    pub database: &'static str,
}

pub struct LiveCheck;

impl Unit for LiveCheck {
    type Kind = Feature;
    type Output = LiveStatus;

    async fn handle(self) -> Self::Output {
        LiveStatus {
            status: "ok",
            service: SERVICE,
        }
    }
}

pub struct ReadyCheck;

impl Unit for ReadyCheck {
    type Kind = Feature;
    type Output = laravel::Result<ReadyStatus>;

    async fn handle(self) -> Self::Output {
        if let Err(error) = laravel::db::query!("SELECT 1").statement().await {
            return Err(laravel::abort_with(503, "Database unavailable").context(error));
        }

        Ok(ReadyStatus {
            status: "ready",
            service: SERVICE,
            database: "ok",
        })
    }
}
