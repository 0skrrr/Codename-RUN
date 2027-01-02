#![allow(clippy::unwrap_used)]

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use codename_run_api::{BasePath, Database, build_router};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const MAX_BODY_BYTES: usize = 100_000;
const COOKIE: &str = "__Secure-codename-run-player=";

fn server(pool: PgPool) -> Router {
    let base_path: BasePath = "/run/".parse().unwrap();
    build_router(&base_path, Database::from_pool(pool)).unwrap()
}

async fn send(
    server: &Router,
    method: Method,
    path: &str,
    site: &str,
    cookie: &str,
    body: Value,
) -> (StatusCode, HeaderMap, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/run/play/v1/{path}"))
        .header("sec-fetch-site", site)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let (parts, body) = server.clone().oneshot(request).await.unwrap().into_parts();
    let bytes = to_bytes(body, MAX_BODY_BYTES).await.unwrap();
    let answer = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (parts.status, parts.headers, answer)
}

#[sqlx::test(migrations = "db/migrations")]
async fn a_browser_signs_in_with_a_cookie_scripts_cannot_read(pool: PgPool) {
    let server = server(pool);
    let (status, headers, answer) = send(
        &server,
        Method::POST,
        "players",
        "same-origin",
        "",
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(answer["playerId"].is_string() && answer["token"].is_null());
    let set_cookie = headers[header::SET_COOKIE].to_str().unwrap();
    for rule in ["HttpOnly", "Secure", "SameSite=Strict", "Path=/run/play;"] {
        assert!(set_cookie.contains(rule), "{rule}");
    }
    let cookie = set_cookie.split(';').next().unwrap();

    let (status, _, me) = send(
        &server,
        Method::GET,
        "me",
        "same-origin",
        cookie,
        Value::Null,
    )
    .await;
    assert_eq!(
        (status, &me["playerId"]),
        (StatusCode::OK, &answer["playerId"])
    );

    let account = json!({"name": "Runner", "password": "four hills over Zlín"});
    let (status, _, _) = send(
        &server,
        Method::POST,
        "account",
        "same-origin",
        cookie,
        account.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, headers, _) = send(
        &server,
        Method::DELETE,
        "sessions",
        "same-origin",
        cookie,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cleared = headers[header::SET_COOKIE].to_str().unwrap();
    assert!(cleared.starts_with(&format!("{COOKIE};")) && cleared.contains("Max-Age=0"));
    let (status, _, _) = send(
        &server,
        Method::GET,
        "me",
        "same-origin",
        cookie,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, headers, answer) = send(
        &server,
        Method::POST,
        "sessions",
        "same-origin",
        "",
        account,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(headers.contains_key(header::SET_COOKIE) && answer["token"].is_null());
}

#[sqlx::test(migrations = "db/migrations")]
async fn other_websites_cannot_act_for_a_player(pool: PgPool) {
    let server = server(pool);
    for site in ["cross-site", "same-site", "none"] {
        let (status, headers, _) =
            send(&server, Method::POST, "players", site, "", Value::Null).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{site}");
        assert!(!headers.contains_key(header::SET_COOKIE));
    }
}
