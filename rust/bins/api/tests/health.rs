use laravel::testing::prelude::*;

#[laravel::test]
async fn live_endpoint_reports_ok(app: Application) {
    app.get("/live").await.assert_ok().assert_json(json!({
        "status": "ok",
        "service": "flexipa_api"
    }));
}

#[laravel::test]
async fn ready_endpoint_reports_database_ok(app: Application) {
    app.get("/ready").await.assert_ok().assert_json(json!({
        "status": "ready",
        "service": "flexipa_api",
        "database": "ok"
    }));
}

#[laravel::test]
async fn openapi_json_is_served(app: Application) {
    app.get("/openapi.json").await.assert_ok();
}
