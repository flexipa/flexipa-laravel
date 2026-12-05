use laravel::testing::prelude::*;
use utoipa::OpenApi;

#[laravel::test]
async fn openapi_is_v32_with_probe_schemas(app: Application) {
    let doc = app::openapi::ApiDoc::openapi();
    let value = serde_json::to_value(&doc).expect("serialize openapi");
    assert_eq!(value["openapi"], "3.2.0");
    let schemas = value["components"]["schemas"].as_object().expect("schemas");
    assert!(
        schemas.contains_key("LiveStatus"),
        "got {:?}",
        schemas.keys().collect::<Vec<_>>()
    );
    assert!(
        schemas.contains_key("ReadyStatus"),
        "got {:?}",
        schemas.keys().collect::<Vec<_>>()
    );
    assert!(
        schemas.contains_key("ProblemDetails"),
        "got {:?}",
        schemas.keys().collect::<Vec<_>>()
    );
    assert!(!schemas.contains_key("HealthStatus"));
    assert_eq!(
        value["paths"]["/live"]["get"]["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/LiveStatus"
    );
    assert_eq!(
        value["paths"]["/ready"]["get"]["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/ReadyStatus"
    );

    app.get("/openapi.json").await.assert_ok();
}
