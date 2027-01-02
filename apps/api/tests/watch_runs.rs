#![allow(clippy::unwrap_used)]

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use codename_run_api::{BasePath, Database, build_router};
use codename_run_api_contract::{
    Activity, CLAIM_WATCH_LINK_PATH, CLIENT_HEADER, CONFIRM_WATCH_LINK_PATH, FinishedRun,
    LinkedWatch, PLAYERS_PATH, Platform, RegisteredPlayer, RunKind, RunResult, RunStatus,
    WATCH_LINKS_PATH, WatchLink, run_path, run_result_path,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const UPLOADS: &str = include_str!("../../garmin/test/fixtures/uploaded-run.json");
const MAX_ANSWER_BYTES: usize = 1024 * 1024;

#[derive(Deserialize)]
struct WatchUpload {
    path: String,
    content: Value,
}

struct Watch {
    server: Router,
    phone_token: String,
    token: String,
}

impl Watch {
    async fn link(pool: PgPool) -> Self {
        let base_path: BasePath = "/".parse().unwrap();
        let server = build_router(&base_path, Database::from_pool(pool)).unwrap();
        let (_, phone) = send(&server, Method::POST, PLAYERS_PATH, "", Body::empty()).await;
        let phone: RegisteredPlayer = serde_json::from_slice(&phone).unwrap();
        let (_, link) = send(&server, Method::POST, WATCH_LINKS_PATH, "", "{}".into()).await;
        let link: WatchLink = serde_json::from_slice(&link).unwrap();
        let code = json!({ "code": link.code }).to_string().into();
        let claim = || json!({ "linkSecret": link.link_secret }).to_string().into();
        let waiting = send(&server, Method::POST, CLAIM_WATCH_LINK_PATH, "", claim()).await;
        let confirmed = send(
            &server,
            Method::POST,
            CONFIRM_WATCH_LINK_PATH,
            &phone.token,
            code,
        )
        .await;
        let claimed = send(&server, Method::POST, CLAIM_WATCH_LINK_PATH, "", claim()).await;
        assert_eq!(waiting.0, StatusCode::ACCEPTED);
        assert_eq!(confirmed.0, StatusCode::NO_CONTENT);
        let watch: LinkedWatch = serde_json::from_slice(&claimed.1).unwrap();
        Self {
            server,
            phone_token: phone.token,
            token: watch.token.0,
        }
    }

    async fn upload(&self, path: &str, content: &Value) -> StatusCode {
        let body = content.to_string().into();
        send(&self.server, Method::PUT, path, &self.token, body)
            .await
            .0
    }

    async fn send(&self, upload: &WatchUpload) -> StatusCode {
        self.upload(&upload.path, &upload.content).await
    }

    async fn stored_run(&self, upload: &WatchUpload) -> FinishedRun {
        let run_id = upload.path.rsplit('/').next().unwrap().parse().unwrap();
        let path = run_path(run_id);
        let (status, run) = send(
            &self.server,
            Method::GET,
            &path,
            &self.phone_token,
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        serde_json::from_slice(&run).unwrap()
    }
}

async fn send(
    server: &Router,
    method: Method,
    path: &str,
    token: &str,
    body: Body,
) -> (StatusCode, Vec<u8>) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header(CLIENT_HEADER, concat!("garmin/", env!("CARGO_PKG_VERSION")))
        .body(body)
        .unwrap();
    let response = server.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), MAX_ANSWER_BYTES)
        .await
        .unwrap();
    (status, body.to_vec())
}

fn uploads() -> (Vec<WatchUpload>, WatchUpload) {
    let mut parts: Vec<WatchUpload> = serde_json::from_str(UPLOADS).unwrap();
    let finish = parts.pop().unwrap();
    (parts, finish)
}

async fn count_parts(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM watch_run_parts")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = false)]
async fn builds_a_normal_run_from_what_the_watch_sends(pool: PgPool) {
    let watch = Watch::link(pool.clone()).await;
    let (parts, finish) = uploads();

    for part in &parts {
        assert_eq!(watch.send(part).await, StatusCode::OK);
    }
    assert_eq!(watch.send(&finish).await, StatusCode::OK);

    let run = watch.stored_run(&finish).await;
    assert_eq!(run.platform, Platform::Garmin);
    assert_eq!(run.activity, Some(Activity::Run));
    assert_eq!(run.kind, Some(RunKind::Territory));
    assert_eq!(run.segments.len(), 2);
    let started_at_ms = run.segments[0].started_at_ms;
    let first = &run.segments[0].points;
    assert_eq!(first.len(), 4);
    assert_eq!(first[0].recorded_at_ms, started_at_ms + 1000);
    assert!(first[0].gps_time_ms.is_some());
    assert_eq!(first[3].recorded_at_ms, started_at_ms + 4000);
    assert_eq!(
        (first[3].latitude, first[3].longitude),
        (49.226_412, 17.667_191)
    );
    assert_eq!(first[0].accuracy_meters, Some(5.0));
    assert_eq!(first[3].accuracy_meters, Some(50.0));
    assert_eq!(first[0].altitude_meters, Some(230.0));
    assert_eq!(first[3].altitude_meters, None);
    assert_eq!(first[0].speed_meters_per_second, Some(3.0));
    assert_eq!(first[0].steps_per_minute, Some(172.0));
    assert_eq!(first[3].steps_per_minute, Some(172.0));

    let southern = &run.segments[1].points[0];
    assert_eq!((southern.latitude, southern.longitude), (-33.9, -70.5));
    assert_eq!(southern.accuracy_meters, Some(15.0));
    assert_eq!(southern.altitude_meters, Some(-12.5));
    assert_eq!(southern.speed_meters_per_second, Some(63.5));
    assert_eq!(southern.steps_per_minute, None);
    assert_eq!(count_parts(&pool).await, 0);
}

#[sqlx::test(migrations = false)]
async fn a_watch_reads_the_result_of_its_run(pool: PgPool) {
    let watch = Watch::link(pool.clone()).await;
    let (parts, finish) = uploads();
    for upload in parts.iter().chain([&finish]) {
        assert_eq!(watch.send(upload).await, StatusCode::OK);
    }

    let run_id = finish.path.rsplit('/').next().unwrap().parse().unwrap();
    let path = run_result_path(run_id);
    let (status, result) = send(
        &watch.server,
        Method::GET,
        &path,
        &watch.token,
        Body::empty(),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let result: RunResult = serde_json::from_slice(&result).unwrap();
    assert_eq!(result.status, RunStatus::Rejected);
    assert!(result.reason.is_some());
}

#[sqlx::test(migrations = false)]
async fn repeating_any_step_changes_nothing(pool: PgPool) {
    let watch = Watch::link(pool.clone()).await;
    let (parts, finish) = uploads();

    for part in parts.iter().chain(&parts) {
        assert_eq!(watch.send(part).await, StatusCode::OK);
    }
    assert_eq!(watch.send(&finish).await, StatusCode::OK);
    let run = watch.stored_run(&finish).await;
    assert_eq!(watch.send(&finish).await, StatusCode::OK);

    assert_eq!(watch.stored_run(&finish).await, run);
}

#[sqlx::test(migrations = false)]
async fn asks_for_the_parts_again_when_one_is_missing(pool: PgPool) {
    let watch = Watch::link(pool.clone()).await;
    let (parts, finish) = uploads();

    watch.send(&parts[1]).await;
    assert_eq!(watch.send(&finish).await, StatusCode::CONFLICT);
    watch.send(&parts[0]).await;
    assert_eq!(watch.send(&finish).await, StatusCode::OK);
}

#[sqlx::test(migrations = false)]
async fn keeps_players_apart(pool: PgPool) {
    let watch = Watch::link(pool.clone()).await;
    let other_watch = Watch::link(pool.clone()).await;
    let (parts, finish) = uploads();

    for part in &parts {
        watch.send(part).await;
    }
    assert_eq!(other_watch.send(&finish).await, StatusCode::CONFLICT);
    let stranger = Watch {
        server: watch.server,
        phone_token: String::new(),
        token: String::new(),
    };
    assert_eq!(stranger.send(&parts[0]).await, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = false)]
async fn refuses_what_a_watch_would_never_send(pool: PgPool) {
    let watch = Watch::link(pool.clone()).await;
    let (parts, finish) = uploads();
    let track = parts[0].content["track"].as_str().unwrap();
    let truncated = json!({ "track": &track[..track.len() - 4] });
    let unknown_version = json!({ "track": format!("Ag{}", &track[2..]) });

    for content in [
        json!({ "track": "?" }),
        truncated,
        unknown_version,
        json!({}),
    ] {
        assert_eq!(
            watch.upload(&parts[0].path, &content).await,
            StatusCode::BAD_REQUEST
        );
    }
    for part in &parts {
        watch.send(part).await;
    }
    let mut without_segments = finish.content.clone();
    without_segments["segments"] = json!([]);
    assert_eq!(
        watch.upload(&finish.path, &without_segments).await,
        StatusCode::BAD_REQUEST
    );
}
