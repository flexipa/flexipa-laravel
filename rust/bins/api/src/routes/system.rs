use laravel::prelude::*;

use flexipa_system::http::health;

/// Unversioned probes (liveness / readiness).
pub fn routes(route: &mut Router) {
    route.get("/live", health::live);
    route.get("/ready", health::ready);
}
