#![allow(clippy::unwrap_used)]

use axum::{
    body::{Body, to_bytes},
    http::{Request, Response, StatusCode},
};
use codename_run_api::{BasePath, Database, build_router};
use codename_run_api_contract::{CompatibilityResponse, CompatibilityStatus};
use tower::ServiceExt;

const MAX_BODY_BYTES: usize = 10_000;

async fn get(uri: &str) -> Response<Body> {
    get_under("/", uri).await
}

async fn get_under(base_path: &str, uri: &str) -> Response<Body> {
    let base_path: BasePath = base_path.parse().unwrap();
    let request = Request::get(uri).body(Body::empty()).unwrap();
    build_router(&base_path, Database::not_set_up())
        .unwrap()
        .oneshot(request)
        .await
        .unwrap()
}

async fn compatibility(uri: &str) -> CompatibilityResponse {
    let response = get(uri).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), MAX_BODY_BYTES)
        .await
        .unwrap();
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn supports_the_current_version() {
    let uri = format!(
        "/v1/compatibility?platform=android&version={}",
        env!("CARGO_PKG_VERSION")
    );

    assert_eq!(
        compatibility(&uri).await.status,
        CompatibilityStatus::Supported
    );
}

#[tokio::test]
async fn requires_an_update_from_versions_before_the_first_release() {
    let response = compatibility("/v1/compatibility?platform=linux&version=0.0.0").await;

    assert_eq!(response.status, CompatibilityStatus::UpdateRequired);
}

#[tokio::test]
async fn rejects_invalid_queries() {
    for query in [
        "",
        "platform=toaster&version=0.1.0",
        "platform=android&version=latest",
        "platform=android",
        "platform=android&version=0.1.0&debug=1",
    ] {
        let response = get(&format!("/v1/compatibility?{query}")).await;

        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{query}");
    }
}

#[tokio::test]
async fn sends_security_headers() {
    let response = get("/health").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    assert_eq!(response.headers()["cache-control"], "no-store");
}

#[tokio::test]
async fn answers_only_under_its_base_path() {
    let inside = get_under("/codename-run/", "/codename-run/health").await;
    let outside = get_under("/codename-run/", "/health").await;

    assert_eq!(inside.status(), StatusCode::OK);
    assert_eq!(outside.status(), StatusCode::NOT_FOUND);
    assert_eq!(outside.headers()["x-content-type-options"], "nosniff");
}

#[tokio::test]
async fn health_names_the_running_build() {
    let response = get("/health").await;
    let body = to_bytes(response.into_body(), MAX_BODY_BYTES)
        .await
        .unwrap();

    let expected = option_env!("CODENAME_RUN_COMMIT").unwrap_or("development");
    assert_eq!(body, expected.as_bytes());
}
