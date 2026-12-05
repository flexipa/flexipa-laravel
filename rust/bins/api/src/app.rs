use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_errors(|errors, _| {
            crate::http::problem::install(errors);
        })
        .with_routing(|routing, _| {
            routing
                .api(routes::api::routes)
                .api_prefix("/v1")
                .routes(routes::system::routes)
                .routes(routes::docs::routes)
                .channels(routes::channels::routes);
        })
}

pub fn create() -> Application {
    configure().create()
}
