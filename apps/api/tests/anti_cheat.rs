#![allow(clippy::unwrap_used)]

mod support;

use axum::http::Method;
use codename_run_api_contract::{
    ErrorCode, RUN_STARTS_PATH, RunId, RunReason, RunResult, RunStart, RunStatus, run_path,
    run_result_path,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use support::{Game, hours_ago, recordings::Recording};

const METERS_TO_DELHI: f64 = 4_300_000.0;

fn square(hours: f64) -> Recording {
    Recording::square(700.0).starting_at(hours_ago(hours))
}

fn reason(result: &RunResult) -> (RunStatus, Option<RunReason>) {
    (result.status, result.reason)
}

const HELD: (RunStatus, Option<RunReason>) = (RunStatus::Held, Some(RunReason::UnderReview));

fn rejected(reason: RunReason) -> (RunStatus, Option<RunReason>) {
    (RunStatus::Rejected, Some(reason))
}

fn with_every_point(mut run: Value, key: &str, value: &Value) -> Value {
    for point in run["segments"][0]["points"].as_array_mut().unwrap() {
        point[key] = value.clone();
    }
    run
}

#[sqlx::test(migrations = false)]
async fn a_held_run_changes_no_land(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    let mut partly_mocked = square(2.0).json();
    partly_mocked["segments"][0]["points"][5]["isMock"] = json!(true);

    let result = player.upload(&partly_mocked).await;

    assert_eq!(reason(&result), HELD);
    assert_eq!(player.me().await.hexes, 0);
}

#[sqlx::test(migrations = false)]
async fn impossible_recordings_are_rejected(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    let cases = [
        (square(60.0).json(), RunReason::TooLate),
        (square(-2.0).json(), RunReason::InvalidTimes),
        (square(3.0).at_kmh(60.0).json(), RunReason::TooFast),
        (
            with_every_point(square(4.0).json(), "isMock", &json!(true)),
            RunReason::NoUsablePoints,
        ),
        (
            with_every_point(square(5.0).json(), "accuracyMeters", &json!(80)),
            RunReason::NoUsablePoints,
        ),
    ];

    for (run, expected) in cases {
        assert_eq!(reason(&player.upload(&run).await), rejected(expected));
    }
    assert_eq!(player.me().await.hexes, 0);
}

#[sqlx::test(migrations = false)]
async fn a_track_counts_once_for_everyone(pool: PgPool) {
    let game = Game::new(pool);
    let (first, second) = (game.player().await, game.player().await);
    let run = square(30.0);
    let mut moved_in_time = run.clone();
    moved_in_time.started_at_ms = hours_ago(3.0);
    let with_new_noise = run.clone().starting_at(hours_ago(5.0)).with_noise(2);

    assert_eq!(first.run(run.clone()).await.status, RunStatus::Counted);

    assert_eq!(
        reason(&first.run(moved_in_time.clone()).await),
        rejected(RunReason::DuplicateTrack)
    );
    assert_eq!(reason(&second.run(run).await), HELD);
    assert_eq!(reason(&game.player().await.run(moved_in_time).await), HELD);
    assert_eq!(reason(&second.run(with_new_noise).await), HELD);
}

#[sqlx::test(migrations = false)]
async fn a_changed_phone_clock_does_not_make_a_new_day(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    player.run(square(5.0)).await;
    let mut again = square(2.0).at_kmh(11.0);
    let gps_started_at_ms = again.started_at_ms;
    again.started_at_ms -= 24 * support::HOUR_MS;
    let mut run = again.json();
    for (second, point) in run["segments"][0]["points"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        point["gpsTimeMs"] = json!(gps_started_at_ms + second as i64 * 1000);
    }

    let result = player.upload(&run).await;

    assert_eq!(result.status, RunStatus::Counted);
    assert_eq!(result.strengthened_hexes, 0);
}

#[sqlx::test(migrations = false)]
async fn a_deleted_run_cannot_be_used_again(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    let run = square(3.0);
    let run_id = RunId::new_v4();
    player
        .send(Method::PUT, &run_path(run_id), &run.json())
        .await
        .assert_ok();
    player
        .send(Method::DELETE, &run_path(run_id), &())
        .await
        .assert_ok();

    player
        .send(Method::GET, &run_result_path(run_id), &())
        .await
        .assert_error(ErrorCode::RunNotFound);
    assert_eq!(
        reason(&player.run(run).await),
        rejected(RunReason::DuplicateTrack)
    );
}

#[sqlx::test(migrations = false)]
async fn a_player_is_in_one_place_at_a_time(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    player.run(square(3.0)).await;

    let overlapping = player
        .run(Recording::square_at((5000.0, 0.0), 700.0).starting_at(hours_ago(2.9)))
        .await;
    let far_away = player
        .run(Recording::square_at((METERS_TO_DELHI, 0.0), 700.0).starting_at(hours_ago(1.5)))
        .await;

    assert_eq!(
        reason(&overlapping),
        rejected(RunReason::OverlapsAnotherRun)
    );
    assert_eq!(reason(&far_away), HELD);
}

#[sqlx::test(migrations = false)]
async fn a_run_without_steps_counts_like_a_ride(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;

    let result = player.run(square(3.0).with_cadence(Some(10.0))).await;

    assert_eq!(result.status, RunStatus::Counted);
    assert_eq!(result.claimed_hexes, 0);
    assert!(result.started_hexes > 50);
}

#[sqlx::test(migrations = false)]
async fn a_suspended_player_earns_nothing_until_review(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    game.sql("UPDATE players SET suspended_at = now()").await;

    assert_eq!(reason(&player.run(square(3.0)).await), HELD);
    assert!(player.me().await.is_limited);
}

#[sqlx::test(migrations = false)]
async fn anti_cheat_and_rides_follow_the_live_switches(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    player.me().await;
    game.change_settings(json!({
        "rules.antiCheat.isOn": false,
        "rules.rides.isOn": false,
        "rules.runs.isAccountRequired": false,
    }))
    .await;
    let mut partly_mocked = square(5.0).json();
    partly_mocked["segments"][0]["points"][5]["isMock"] = json!(true);

    assert_eq!(
        player.upload(&partly_mocked).await.status,
        RunStatus::Counted
    );
    assert_eq!(
        reason(&player.run(square(3.0).riding()).await),
        rejected(RunReason::ActivityNotAllowed)
    );
    game.change_settings(json!({ "rules.runs.isAccountRequired": true }))
        .await;
    assert_eq!(
        reason(&player.run(square(2.0)).await),
        rejected(RunReason::AccountRequired)
    );
}

#[sqlx::test(migrations = false)]
async fn a_start_code_belongs_to_one_run(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    player.me().await;
    game.change_settings(json!({ "rules.antiCheat.points.missingStartCode": 100 }))
        .await;
    let start: RunStart = player
        .send(Method::POST, RUN_STARTS_PATH, &())
        .await
        .assert_ok()
        .json();
    game.sql("UPDATE run_starts SET issued_at = now() - interval '2 days'")
        .await;
    let coded = |hours, kmh| {
        let mut run = square(hours).at_kmh(kmh).json();
        run["startCode"] = json!(start.start_code);
        run
    };

    assert_eq!(
        player.upload(&coded(30.0, 10.0)).await.status,
        RunStatus::Counted
    );
    assert_eq!(reason(&player.upload(&coded(3.0, 11.0)).await), HELD);
}

#[sqlx::test(migrations = false)]
async fn switched_off_uploads_keep_runs_on_the_phone(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    player.me().await;
    game.change_settings(json!({ "app.switches.uploadsEnabled": false }))
        .await;

    player
        .send(Method::PUT, &run_path(RunId::new_v4()), &square(2.0).json())
        .await
        .assert_error(ErrorCode::Unavailable);
}
