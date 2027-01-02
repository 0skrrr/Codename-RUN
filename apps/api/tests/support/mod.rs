#![allow(dead_code, clippy::unwrap_used)]

#[path = "../../../../packages/game-rules/tests/support/mod.rs"]
pub mod recordings;

use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use codename_run_api::{BasePath, Database, build_router};
use codename_run_api_contract::{
    CLIENT_HEADER, ErrorCode, ErrorResponse, MAX_RUN_BYTES, ME_PATH, Me, PLACES_PATH, PLAYERS_PATH,
    Places, RegisteredPlayer, RunId, RunResult, TERRITORY_PATH, TRADE_PATH, Territory, Trade,
    run_path, run_result_path,
};
use recordings::Recording;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::time::{SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

pub const HOUR_MS: i64 = 3_600_000;
pub const ZLIN_BOX: &str = "west=17.6&south=49.18&east=17.74&north=49.28";

pub struct Answer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

impl Answer {
    pub fn json<T: DeserializeOwned>(&self) -> T {
        serde_json::from_slice(&self.body).unwrap()
    }

    #[track_caller]
    pub fn assert_ok(&self) -> &Self {
        assert!(
            self.status.is_success(),
            "{} {:?}",
            self.status,
            String::from_utf8_lossy(&self.body)
        );
        self
    }

    #[track_caller]
    pub fn assert_error(&self, code: ErrorCode) {
        assert!(!self.status.is_success(), "{}", self.status);
        assert_eq!(self.json::<ErrorResponse>().code, code);
    }
}

pub struct Game {
    pub server: Router,
    pub database: Database,
    pub pool: PgPool,
}

impl Game {
    pub fn new(pool: PgPool) -> Self {
        let base_path: BasePath = "/".parse().unwrap();
        let database = Database::from_pool(pool.clone());
        Self {
            server: build_router(&base_path, database.clone()).unwrap(),
            database,
            pool,
        }
    }

    pub async fn player(&self) -> Player {
        let answer = send(&self.server, Method::POST, PLAYERS_PATH, None, &()).await;
        let registered: RegisteredPlayer = answer.assert_ok().json();
        self.player_with_token(registered.token)
    }

    pub fn player_with_token(&self, token: String) -> Player {
        Player {
            server: self.server.clone(),
            token,
        }
    }

    pub async fn player_who_ran(&self, recording: Recording) -> Player {
        let player = self.player().await;
        player.run(recording).await;
        player
    }

    pub async fn change_settings(&self, settings: Value) {
        sqlx::query(
            "INSERT INTO settings_revisions (revision, document, admin_name, note)
             SELECT coalesce(max(revision), 0) + 1, $1, 'test', '' FROM settings_revisions",
        )
        .bind(json!({ "settings": settings }))
        .execute(&self.pool)
        .await
        .unwrap();
    }

    pub async fn sql(&self, statement: &'static str) {
        sqlx::query(statement).execute(&self.pool).await.unwrap();
    }

    pub async fn advance(&self) {
        codename_run_api::advance_game(&self.database)
            .await
            .unwrap();
    }
}

pub struct Player {
    pub server: Router,
    pub token: String,
}

impl Player {
    pub async fn send(&self, method: Method, path: &str, body: &impl Serialize) -> Answer {
        send(&self.server, method, path, Some(&self.token), body).await
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> T {
        self.send(Method::GET, path, &()).await.assert_ok().json()
    }

    pub async fn upload(&self, run: &Value) -> RunResult {
        self.upload_as(RunId::new_v4(), run).await
    }

    pub async fn upload_as(&self, run_id: RunId, run: &Value) -> RunResult {
        self.send(Method::PUT, &run_path(run_id), run)
            .await
            .assert_ok();
        self.get(&run_result_path(run_id)).await
    }

    pub async fn run(&self, recording: Recording) -> RunResult {
        self.upload(&recording.json()).await
    }

    pub async fn me(&self) -> Me {
        self.get(ME_PATH).await
    }

    pub async fn trade(&self) -> Trade {
        self.get(TRADE_PATH).await
    }

    pub async fn places(&self) -> Places {
        self.get(&format!("{PLACES_PATH}?{ZLIN_BOX}")).await
    }

    pub async fn territory(&self, resolution: u8) -> Territory {
        self.get(&territory_path(resolution)).await
    }

    pub async fn strengths(&self) -> Vec<i32> {
        let territory = self.territory(11).await;
        territory
            .owners
            .into_iter()
            .filter(|owner| owner.owner.is_me)
            .flat_map(|owner| owner.hexes)
            .map(|hex| hex.1)
            .collect()
    }
}

pub fn territory_path(resolution: u8) -> String {
    format!("{TERRITORY_PATH}?{ZLIN_BOX}&resolution={resolution}")
}

pub async fn send(
    server: &Router,
    method: Method,
    path: &str,
    token: Option<&str>,
    body: &impl Serialize,
) -> Answer {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header(CLIENT_HEADER, "android/0.0.1")
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let body = Body::from(serde_json::to_vec(body).unwrap());
    answer(server, request.body(body).unwrap()).await
}

pub async fn answer(server: &Router, request: Request<Body>) -> Answer {
    let response = server.clone().oneshot(request).await.unwrap();
    Answer {
        status: response.status(),
        headers: response.headers().clone(),
        body: to_bytes(response.into_body(), MAX_RUN_BYTES).await.unwrap(),
    }
}

pub fn hours_ago(hours: f64) -> i64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    now.as_millis() as i64 - (hours * HOUR_MS as f64) as i64
}
