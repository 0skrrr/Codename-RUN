#![allow(clippy::unwrap_used)]

mod support;

use axum::http::Method;
use codename_run_api_contract::{RUNS_PATH, RunId, RunList, RunReason, RunStatus, run_path};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, migrate::Migrator};
use support::{Game, hours_ago, recordings::Recording};
use uuid::Uuid;

static MIGRATIONS: Migrator = sqlx::migrate!("db/migrations");

const FIRST_RELEASE: i64 = 1;
const OLD_TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn old_run(hours: f64, kmh: f64) -> Value {
    let recording = Recording::square(700.0)
        .starting_at(hours_ago(hours))
        .at_kmh(kmh);
    let mut run = recording.json();
    run.as_object_mut().unwrap().remove("activity");
    run.as_object_mut().unwrap().remove("kind");
    run
}

async fn store_as_first_release(pool: &PgPool, player_id: Uuid, run: &Value) -> RunId {
    let run_id = RunId::new_v4();
    sqlx::query(
        "INSERT INTO runs (player_id, run_id, platform, app_version, started_at_ms,
            finished_at_ms, point_count, original_recording, uploaded_at)
         VALUES ($1, $2, 'android', '0.0.1', $3, $4, 1, $5, to_timestamp($4 / 1000.0))",
    )
    .bind(player_id)
    .bind(run_id)
    .bind(run["startedAtMs"].as_i64())
    .bind(run["finishedAtMs"].as_i64())
    .bind(serde_json::to_vec(run).unwrap())
    .execute(pool)
    .await
    .unwrap();
    run_id
}

#[sqlx::test(migrations = false)]
async fn players_and_runs_of_the_first_release_survive(pool: PgPool) {
    MIGRATIONS.run_to(FIRST_RELEASE, &pool).await.unwrap();
    let player_id = Uuid::new_v4();
    sqlx::query("INSERT INTO players (id, token_hash) VALUES ($1, $2)")
        .bind(player_id)
        .bind(Sha256::digest(OLD_TOKEN).to_vec())
        .execute(&pool)
        .await
        .unwrap();
    let broken = json!({ "startedAtMs": 1_000, "finishedAtMs": 2_000 });
    let mut stored = Vec::new();
    for run in [old_run(900.0, 10.0), old_run(3.0, 11.0), broken] {
        let run_id = store_as_first_release(&pool, player_id, &run).await;
        stored.push((run_id, run));
    }

    let game = Game::new(pool);
    let player = game.player_with_token(OLD_TOKEN.to_owned());
    let before: RunList = player.get(RUNS_PATH).await;
    assert_eq!(before.runs.len(), stored.len());
    for _ in 0..4 {
        let _ = codename_run_api::advance_game(&game.database).await;
    }

    let after: RunList = player.get(RUNS_PATH).await;
    let outcome = |index: usize| {
        let run = after.runs.iter().find(|run| run.run_id == stored[index].0);
        let result = run.unwrap().result.clone().unwrap();
        (result.status, result.reason)
    };
    assert_eq!(outcome(0), (RunStatus::Counted, None));
    assert_eq!(outcome(1), (RunStatus::Counted, None));
    assert_eq!(outcome(2), (RunStatus::Held, Some(RunReason::UnderReview)));
    assert!(player.me().await.hexes > 100);
    for (run_id, run) in &stored {
        let answer = player.send(Method::GET, &run_path(*run_id), &()).await;
        assert!(answer.body == serde_json::to_vec(run).unwrap());
    }
}
