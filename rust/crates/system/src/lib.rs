//! System bounded context: health and other cross-cutting API concerns.

pub mod features {
    pub mod health_check;
}

pub mod http {
    pub mod health;
}

pub use features::health_check::{LiveCheck, LiveStatus, ReadyCheck, ReadyStatus};
pub use http::health;
