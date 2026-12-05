use laravel::axum::response::Html;
use laravel::prelude::*;
use utoipa::OpenApi;
use utoipa_scalar::Scalar;

use crate::openapi::ApiDoc;

pub async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

pub async fn scalar() -> Html<String> {
    Html(Scalar::new(ApiDoc::openapi()).to_html())
}
