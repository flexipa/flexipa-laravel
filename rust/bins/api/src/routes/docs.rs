use laravel::prelude::*;

use crate::http::handlers::docs;

pub fn routes(route: &mut Router) {
    route.get("/openapi.json", docs::openapi_json);
    route.get("/docs", docs::scalar);
}
