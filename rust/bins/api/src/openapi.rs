use utoipa::OpenApi;

use flexipa_foundation::ProblemDetails;
use flexipa_system::features::health_check::{LiveStatus, ReadyStatus};
use flexipa_system::http::health;

#[derive(OpenApi)]
#[openapi(
    version = "3.2.0",
    info(
        title = "Flexipa API",
        version = "0.1.0",
        description = "Manufacturing ERP API hosted at api.flexipa.com"
    ),
    paths(health::live, health::ready),
    components(schemas(LiveStatus, ReadyStatus, ProblemDetails)),
    tags(
        (name = "system", description = "Cross-cutting system endpoints")
    ),
    servers(
        (url = "http://localhost:8000", description = "Local API"),
        (url = "https://api.flexipa.com", description = "Production API host")
    )
)]
pub struct ApiDoc;
