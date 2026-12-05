use laravel::testing::prelude::*;

#[laravel::test]
async fn missing_api_route_returns_rfc9457_problem(app: Application) {
    app.get("/v1/does-not-exist")
        .header("accept", "application/json")
        .await
        .assert_not_found()
        .assert_header("content-type", "application/problem+json")
        .assert_json(json!({
            "type": "about:blank",
            "title": "Not Found",
            "status": 404,
            "detail": "Not Found",
            "instance": "/v1/does-not-exist"
        }));
}
