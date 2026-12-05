//! Rewrite Laravel JSON errors as RFC 9457 Problem Details.

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use flexipa_foundation::{PROBLEM_JSON, ProblemDetails};
use laravel::axum::body::Body;
use laravel::errors::Errors;
use laravel::http::{HeaderValue, IntoResponse, Json, Request, Response, header};
use serde_json::Value;

/// Install a global responder that converts JSON error bodies to `application/problem+json`.
pub fn install(errors: &mut Errors) {
    errors.respond(|response, _error, request| rewrite(response, request));
}

fn rewrite(response: Response, request: &Request) -> Response {
    if !request.expects_json() {
        return response;
    }

    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if !content_type.starts_with("application/json") {
        return response;
    }

    let status = response.status();
    let title = status.canonical_reason().unwrap_or("Error");
    let instance = Some(request.uri().path().to_owned());

    let retry_after = response.headers().get(header::RETRY_AFTER).cloned();

    let (_parts, body) = response.into_http().into_parts();
    let Some(bytes) = sync_collect(body) else {
        return (status, "").into_response();
    };

    let laravel_body = serde_json::from_slice::<Value>(&bytes).unwrap_or(Value::Null);
    let problem = ProblemDetails::from_laravel_json(status.as_u16(), title, &laravel_body, instance);

    let mut rebuilt = (status, Json(problem)).into_response();
    rebuilt
        .headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(PROBLEM_JSON));
    if let Some(value) = retry_after {
        rebuilt.headers_mut().insert(header::RETRY_AFTER, value);
    }

    rebuilt
}

/// Drain an in-memory Axum body without awaiting (JSON errors are always buffered).
fn sync_collect(mut body: Body) -> Option<bytes::Bytes> {
    use http_body::Body as _;

    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut collected = Vec::new();

    loop {
        match Pin::new(&mut body).poll_frame(&mut cx) {
            Poll::Ready(Some(Ok(frame))) => {
                if let Ok(data) = frame.into_data() {
                    collected.extend_from_slice(&data);
                }
            }
            Poll::Ready(Some(Err(_))) => return None,
            Poll::Ready(None) => return Some(bytes::Bytes::from(collected)),
            Poll::Pending => return None,
        }
    }
}
