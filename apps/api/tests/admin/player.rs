use crate::panel::{Answer, Panel};
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use codename_run_api_contract::CLIENT_HEADER;
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const CLIENT: &str = "android/0.1.0";
const RUN_MINUTES: i64 = 20;
const SECONDS_BETWEEN_POINTS: i64 = 5;
const SLOW_AND_FAST_DEGREES: [f64; 2] = [0.000_11, 0.000_14];

pub struct Player {
    pub id: String,
    token: String,
}

impl Player {
    pub async fn register(panel: &Panel) -> Self {
        let request = Request::post("/run/v1/players").body(Body::empty());
        let answer = panel.send(request.unwrap()).await;
        assert_eq!(answer.status, StatusCode::CREATED);
        Self {
            id: answer.body["playerId"].as_str().unwrap().to_owned(),
            token: answer.body["token"].as_str().unwrap().to_owned(),
        }
    }

    pub async fn with_account(panel: &Panel, name: &str) -> Self {
        let player = Self::register(panel).await;
        let account = json!({"name": name, "password": "a walk along the Dřevnice"});
        let created = player.call(panel, Method::POST, "/account", account).await;
        assert!(created.status.is_success(), "{}", created.body);
        player
    }

    pub async fn call(&self, panel: &Panel, method: Method, path: &str, body: Value) -> Answer {
        let request = Request::builder()
            .method(method)
            .uri(format!("/run/v1{path}"))
            .header(CLIENT_HEADER, CLIENT)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token));
        panel
            .send(request.body(Body::from(body.to_string())).unwrap())
            .await
    }

    pub async fn upload_run(&self, panel: &Panel) -> Uuid {
        let run_id = Uuid::new_v4();
        let path = format!("/runs/{run_id}");
        let stored = self.call(panel, Method::PUT, &path, finished_run()).await;
        assert_eq!(stored.status, StatusCode::CREATED);
        run_id
    }

    pub async fn run_outcome(&self, panel: &Panel, run_id: Uuid) -> Value {
        let path = format!("/runs/{run_id}/result");
        let result = self.call(panel, Method::GET, &path, Value::Null).await.body;
        json!([result["status"], result["reason"]])
    }
}

fn finished_run() -> Value {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let finished_at_ms = i64::try_from(now.as_millis()).unwrap();
    let started_at_ms = finished_at_ms - RUN_MINUTES * 60_000;
    let mut latitude = 49.22;
    let points: Vec<Value> = (0..RUN_MINUTES * 60 / SECONDS_BETWEEN_POINTS)
        .zip(SLOW_AND_FAST_DEGREES.into_iter().cycle())
        .map(|(index, degrees)| {
            latitude += degrees;
            json!({
                "recordedAtMs": started_at_ms + index * SECONDS_BETWEEN_POINTS * 1000,
                "latitude": latitude,
                "longitude": 17.66,
                "accuracyMeters": 5.0,
                "isMock": false
            })
        })
        .collect();
    json!({
        "formatVersion": 1,
        "platform": "android",
        "appVersion": "0.1.0",
        "startedAtMs": started_at_ms,
        "finishedAtMs": finished_at_ms,
        "segments": [{"startedAtMs": started_at_ms, "endedAtMs": finished_at_ms, "points": points}]
    })
}
