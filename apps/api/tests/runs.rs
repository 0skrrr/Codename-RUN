#![allow(clippy::unwrap_used)]

use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use codename_run_api::{BasePath, Database, build_router};
use codename_run_api_contract::{
    ErrorCode, ErrorResponse, MAX_RUN_BYTES, PLAYERS_PATH, RUNS_PATH, RegisteredPlayer, RunId,
    RunList, run_path,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const RUN: RunId = RunId::from_u128(1);
const STARTED_AT_MS: i64 = 1_798_700_000_000;

struct Answer {
    status: StatusCode,
    body: Bytes,
}

impl Answer {
    fn json<T: DeserializeOwned>(&self) -> T {
        serde_json::from_slice(&self.body).unwrap()
    }

    fn assert_error(&self, status: StatusCode, code: ErrorCode) {
        assert_eq!(self.status, status);
        assert_eq!(self.json::<ErrorResponse>().code, code);
    }
}

struct Player {
    server: Router,
    token: String,
}

impl Player {
    async fn register(server: &Router) -> Self {
        let answer = send(server, Method::POST, PLAYERS_PATH, None, Body::empty()).await;
        assert_eq!(answer.status, StatusCode::CREATED);
        Self {
            server: server.clone(),
            token: answer.json::<RegisteredPlayer>().token,
        }
    }

    async fn send(&self, method: Method, path: &str, body: impl Into<Body>) -> Answer {
        send(&self.server, method, path, Some(&self.token), body.into()).await
    }

    async fn upload(&self, run_id: RunId, run: &Value) -> Answer {
        self.send(Method::PUT, &run_path(run_id), run.to_string())
            .await
    }

    async fn read(&self, run_id: RunId) -> Answer {
        self.send(Method::GET, &run_path(run_id), Body::empty())
            .await
    }

    async fn delete(&self, run_id: RunId) -> Answer {
        self.send(Method::DELETE, &run_path(run_id), Body::empty())
            .await
    }

    async fn list(&self, path: &str) -> RunList {
        self.send(Method::GET, path, Body::empty()).await.json()
    }
}

async fn send(
    server: &Router,
    method: Method,
    path: &str,
    token: Option<&str>,
    body: Body,
) -> Answer {
    let mut request = Request::builder().method(method).uri(path);
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let response = server
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    Answer {
        status: response.status(),
        body: to_bytes(response.into_body(), MAX_RUN_BYTES).await.unwrap(),
    }
}

fn server(database: Database) -> Router {
    let base_path: BasePath = "/".parse().unwrap();
    build_router(&base_path, database).unwrap()
}

fn run_started_at(started_at_ms: i64) -> Value {
    json!({
        "formatVersion": 1,
        "platform": "android",
        "appVersion": "0.0.1",
        "startedAtMs": started_at_ms,
        "finishedAtMs": started_at_ms + 2000,
        "segments": [{
            "startedAtMs": started_at_ms,
            "endedAtMs": started_at_ms + 2000,
            "points": [{
                "recordedAtMs": started_at_ms + 1000,
                "latitude": 49.226_412_345_678_9,
                "longitude": 17.667_1,
                "isMock": false
            }]
        }]
    })
}

#[sqlx::test(migrations = false)]
async fn returns_the_recording_exactly_as_it_was_uploaded(pool: PgPool) {
    let player = Player::register(&server(Database::from_pool(pool))).await;
    let recording = format!("  {:#}\n", run_started_at(STARTED_AT_MS));

    let upload = player
        .send(Method::PUT, &run_path(RUN), recording.clone())
        .await;

    assert_eq!(upload.status, StatusCode::CREATED);
    assert_eq!(player.read(RUN).await.body, recording);
}

#[sqlx::test(migrations = false)]
async fn repeating_an_upload_stores_the_run_once(pool: PgPool) {
    let player = Player::register(&server(Database::from_pool(pool))).await;
    let run = run_started_at(STARTED_AT_MS);

    let (first, second) = tokio::join!(player.upload(RUN, &run), player.upload(RUN, &run));
    let reformatted = player
        .send(Method::PUT, &run_path(RUN), format!("{run:#}"))
        .await;

    let mut statuses = [first.status, second.status];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CREATED]);
    assert_eq!(reformatted.status, StatusCode::OK);
    assert_eq!(player.list(RUNS_PATH).await.runs.len(), 1);
}

#[sqlx::test(migrations = false)]
async fn never_replaces_a_stored_run(pool: PgPool) {
    let player = Player::register(&server(Database::from_pool(pool))).await;
    let run = run_started_at(STARTED_AT_MS);
    player.upload(RUN, &run).await;

    player
        .upload(RUN, &run_started_at(STARTED_AT_MS + 1))
        .await
        .assert_error(StatusCode::CONFLICT, ErrorCode::RunConflict);

    assert_eq!(player.read(RUN).await.json::<Value>(), run);
}

#[sqlx::test(migrations = false)]
async fn a_deleted_run_stays_deleted(pool: PgPool) {
    let player = Player::register(&server(Database::from_pool(pool))).await;
    let run = run_started_at(STARTED_AT_MS);
    player.upload(RUN, &run).await;

    assert_eq!(player.delete(RUN).await.status, StatusCode::NO_CONTENT);
    assert_eq!(player.delete(RUN).await.status, StatusCode::NO_CONTENT);

    player
        .read(RUN)
        .await
        .assert_error(StatusCode::NOT_FOUND, ErrorCode::RunNotFound);
    player
        .upload(RUN, &run)
        .await
        .assert_error(StatusCode::GONE, ErrorCode::RunDeleted);
    assert!(player.list(RUNS_PATH).await.runs.is_empty());
}

#[sqlx::test(migrations = false)]
async fn players_cannot_reach_each_others_runs(pool: PgPool) {
    let server = server(Database::from_pool(pool));
    let owner = Player::register(&server).await;
    let other = Player::register(&server).await;
    let run = run_started_at(STARTED_AT_MS);
    owner.upload(RUN, &run).await;

    for answer in [other.read(RUN).await, other.delete(RUN).await] {
        answer.assert_error(StatusCode::NOT_FOUND, ErrorCode::RunNotFound);
    }
    assert!(other.list(RUNS_PATH).await.runs.is_empty());
    let same_id = other.upload(RUN, &run_started_at(STARTED_AT_MS + 1)).await;
    assert_eq!(same_id.status, StatusCode::CREATED);
    assert_eq!(owner.read(RUN).await.json::<Value>(), run);
}

#[sqlx::test(migrations = false)]
async fn every_run_request_needs_a_known_token(pool: PgPool) {
    let server = server(Database::from_pool(pool));
    let unknown_token = "0".repeat(64);
    let requests = [
        (Method::GET, RUNS_PATH.to_owned()),
        (Method::PUT, run_path(RUN)),
        (Method::GET, run_path(RUN)),
        (Method::DELETE, run_path(RUN)),
    ];
    for (method, path) in requests {
        for token in [None, Some("short"), Some(unknown_token.as_str())] {
            send(&server, method.clone(), &path, token, Body::empty())
                .await
                .assert_error(StatusCode::UNAUTHORIZED, ErrorCode::Unauthorized);
        }
    }
}

#[sqlx::test(migrations = false)]
async fn stores_only_a_hash_of_the_token(pool: PgPool) {
    let player = Player::register(&server(Database::from_pool(pool.clone()))).await;

    let is_token_stored: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM players WHERE token_hash::text LIKE '%' || $1 || '%' OR convert_from(token_hash, 'LATIN1') LIKE '%' || $1 || '%')")
            .bind(&player.token)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert!(!is_token_stored);
}

#[sqlx::test(migrations = false)]
async fn lists_runs_newest_first_in_pages(pool: PgPool) {
    const RUNS: i64 = 51;
    let player = Player::register(&server(Database::from_pool(pool))).await;
    for index in 0..RUNS {
        let same_start_for_two = STARTED_AT_MS + index / 2;
        let run_id = RunId::from_u128(u128::try_from(index).unwrap());
        let upload = player
            .upload(run_id, &run_started_at(same_start_for_two))
            .await;
        assert_eq!(upload.status, StatusCode::CREATED);
    }

    let first_page = player.list(RUNS_PATH).await;
    let cursor = String::from(first_page.next.unwrap());
    let last_page = player.list(&format!("{RUNS_PATH}?before={cursor}")).await;

    assert_eq!(last_page.next, None);
    assert_eq!(first_page.runs[0].point_count, 1);
    let listed: Vec<u128> = [first_page.runs, last_page.runs]
        .concat()
        .iter()
        .map(|run| run.run_id.as_u128())
        .collect();
    let newest_first: Vec<u128> = (0..u128::try_from(RUNS).unwrap()).rev().collect();
    assert_eq!(listed, newest_first);
}

#[sqlx::test(migrations = false)]
async fn rejects_invalid_requests(pool: PgPool) {
    let player = Player::register(&server(Database::from_pool(pool))).await;
    let mut future_format = run_started_at(STARTED_AT_MS);
    future_format["formatVersion"] = json!(2);
    let list = |query| format!("{RUNS_PATH}?{query}");

    let answers = [
        player.upload(RUN, &future_format).await,
        player.upload(RUN, &json!({})).await,
        player.send(Method::PUT, &run_path(RUN), "not json").await,
        player
            .send(Method::GET, "/v1/runs/not-an-id", Body::empty())
            .await,
        player
            .send(Method::GET, &list("before=5"), Body::empty())
            .await,
        player
            .send(Method::GET, &list("player=5"), Body::empty())
            .await,
    ];

    for answer in answers {
        answer.assert_error(StatusCode::BAD_REQUEST, ErrorCode::InvalidRequest);
    }
}

#[sqlx::test(migrations = false)]
async fn limits_the_size_of_a_run(pool: PgPool) {
    let player = Player::register(&server(Database::from_pool(pool))).await;
    let mut recording = run_started_at(STARTED_AT_MS).to_string();
    recording.extend(std::iter::repeat_n(' ', MAX_RUN_BYTES - recording.len()));

    let largest = player
        .send(Method::PUT, &run_path(RUN), recording.clone())
        .await;
    recording.push(' ');
    let too_large = player.send(Method::PUT, &run_path(RUN), recording).await;

    assert_eq!(largest.status, StatusCode::CREATED);
    too_large.assert_error(StatusCode::PAYLOAD_TOO_LARGE, ErrorCode::RunTooLarge);
}

#[sqlx::test(migrations = false)]
async fn limits_what_one_player_can_store(pool: PgPool) {
    const FILL_STORAGE: &str = "
        INSERT INTO runs
        SELECT players.id, gen_random_uuid(), 'android', '0.0.1', 0, 0, 0,
            convert_to(repeat(' ', 128 * 1024 * 1024), 'UTF8')
        FROM players, generate_series(1, 8)
    ";
    let server = server(Database::from_pool(pool.clone()));
    let full = Player::register(&server).await;
    sqlx::query(FILL_STORAGE).execute(&pool).await.unwrap();
    let other = Player::register(&server).await;
    let run = run_started_at(STARTED_AT_MS);

    full.upload(RUN, &run)
        .await
        .assert_error(StatusCode::FORBIDDEN, ErrorCode::PlayerStorageFull);
    assert_eq!(other.upload(RUN, &run).await.status, StatusCode::CREATED);
}

#[tokio::test]
async fn answers_unavailable_without_a_working_database() {
    let unreachable = Database::from_url("postgres://nobody@127.0.0.1:1/nothing").unwrap();
    for database in [Database::not_set_up(), unreachable] {
        let server = server(database);

        send(&server, Method::POST, PLAYERS_PATH, None, Body::empty())
            .await
            .assert_error(StatusCode::SERVICE_UNAVAILABLE, ErrorCode::Unavailable);
        let health = send(&server, Method::GET, "/health", None, Body::empty()).await;
        assert_eq!(health.status, StatusCode::OK);
    }
}
