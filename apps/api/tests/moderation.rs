#![allow(clippy::unwrap_used)]

mod support;

use axum::http::Method;
use codename_run_api::moderation;
use codename_run_api_contract::{
    ACCOUNT_PATH, ACCOUNT_RECOVERY_PATH, ErrorCode, PlayerId, REPORTS_PATH, ReviewDecision, RunId,
    RunReason, RunStatus, SignalCode, StrategicPointChange, run_result_path,
};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use support::{Game, Player, hours_ago, recordings::Recording, send};

const PASSWORD: &str = "correct horse";

struct Uploaded {
    player: Player,
    player_id: PlayerId,
    run_id: RunId,
}

impl Uploaded {
    async fn new(game: &Game, run: &Value) -> Self {
        let player = game.player().await;
        let run_id = RunId::new_v4();
        player.upload_as(run_id, run).await;
        Self {
            player_id: player.me().await.player_id,
            player,
            run_id,
        }
    }

    async fn decide(
        &self,
        connection: &mut PgConnection,
        decision: ReviewDecision,
    ) -> Option<ErrorCode> {
        moderation::decide_held_run(connection, self.player_id, self.run_id, decision)
            .await
            .err()
            .map(|error| error.0)
    }

    async fn revoke(&self, connection: &mut PgConnection) -> Option<ErrorCode> {
        moderation::revoke_run(connection, self.player_id, self.run_id)
            .await
            .err()
            .map(|error| error.0)
    }

    async fn outcome(&self) -> (RunStatus, Option<RunReason>) {
        let result: codename_run_api_contract::RunResult =
            self.player.get(&run_result_path(self.run_id)).await;
        (result.status, result.reason)
    }
}

fn square(hours: f64) -> Recording {
    Recording::square(700.0).starting_at(hours_ago(hours))
}

fn partly_mocked(hours: f64) -> Value {
    let mut run = square(hours).json();
    run["segments"][0]["points"][5]["isMock"] = json!(true);
    run
}

#[sqlx::test(migrations = false)]
async fn an_approved_run_claims_its_land(pool: PgPool) {
    let game = Game::new(pool);
    let held = Uploaded::new(&game, &partly_mocked(3.0)).await;
    let mut connection = game.pool.acquire().await.unwrap();

    let list = moderation::list_held_runs(&mut connection, 0)
        .await
        .unwrap();
    let detail = moderation::read_held_run(&mut connection, held.player_id, held.run_id)
        .await
        .unwrap();
    assert_eq!((list.total, &list.runs[0]), (1, &detail.run));
    assert_eq!(detail.run.signals[0].code, SignalCode::MockedLocation);
    assert!(detail.points.len() <= 1000 && detail.points[0].starts_segment);

    assert_eq!(
        held.decide(&mut connection, ReviewDecision::Approve).await,
        None
    );
    assert_eq!(held.outcome().await, (RunStatus::Counted, None));
    assert!(held.player.me().await.hexes > 100);
    assert_eq!(
        held.decide(&mut connection, ReviewDecision::Reject).await,
        Some(ErrorCode::AlreadyDecided)
    );
    let list = moderation::list_held_runs(&mut connection, 0)
        .await
        .unwrap();
    assert!(list.runs.is_empty());
}

#[sqlx::test(migrations = false)]
async fn a_rejected_run_stays_without_reward(pool: PgPool) {
    let game = Game::new(pool);
    let held = Uploaded::new(&game, &partly_mocked(3.0)).await;
    let mut connection = game.pool.acquire().await.unwrap();

    assert_eq!(
        held.decide(&mut connection, ReviewDecision::Reject).await,
        None
    );

    let expected = (RunStatus::Rejected, Some(RunReason::ReviewRejected));
    assert_eq!(held.outcome().await, expected);
    assert_eq!(held.player.me().await.hexes, 0);
    assert_eq!(
        held.decide(&mut connection, ReviewDecision::Approve).await,
        Some(ErrorCode::AlreadyDecided)
    );
}

#[sqlx::test(migrations = false)]
async fn revoking_a_run_gives_land_back(pool: PgPool) {
    let game = Game::new(pool);
    let owner = Uploaded::new(&game, &square(30.0).json()).await;
    let before = owner.player.me().await.hexes;
    let cheater = Uploaded::new(&game, &square(3.0).at_kmh(11.0).json()).await;
    assert!(owner.player.me().await.hexes < before);
    let mut connection = game.pool.acquire().await.unwrap();

    assert_eq!(cheater.revoke(&mut connection).await, None);

    assert_eq!(owner.player.me().await.hexes, before);
    assert_eq!(cheater.player.me().await.hexes, 0);
    let expected = (RunStatus::Rejected, Some(RunReason::Revoked));
    assert_eq!(cheater.outcome().await, expected);
    assert_eq!(
        cheater.revoke(&mut connection).await,
        Some(ErrorCode::AlreadyDecided)
    );
}

#[sqlx::test(migrations = false)]
async fn players_can_be_found_suspended_and_deleted(pool: PgPool) {
    let game = Game::new(pool);
    let uploaded = Uploaded::new(&game, &square(3.0).json()).await;
    let other = game.player().await;
    let account = json!({ "name": "Žofie", "password": PASSWORD });
    let player = &uploaded.player;
    player
        .send(Method::POST, ACCOUNT_PATH, &account)
        .await
        .assert_ok();
    let mut connection = game.pool.acquire().await.unwrap();

    let number = player.me().await.number.to_string();
    for text in ["žof", "ŽOFIE", &number, &uploaded.player_id.to_string()] {
        let found = moderation::search_players(&mut connection, text, 0)
            .await
            .unwrap();
        assert_eq!(found[0].player_id, uploaded.player_id, "{text}");
    }
    let all = moderation::search_players(&mut connection, "", 0)
        .await
        .unwrap();
    assert_eq!(all.len(), 2);

    moderation::suspend_player(&mut connection, uploaded.player_id)
        .await
        .unwrap();
    let detail = moderation::read_player(&mut connection, uploaded.player_id)
        .await
        .unwrap();
    assert!(detail.player.suspended_since_ms.is_some() && player.me().await.is_limited);
    assert_eq!(detail.player.counted_runs, 1);
    assert_eq!(detail.newest_runs[0].run_id, uploaded.run_id);
    moderation::restore_player(&mut connection, uploaded.player_id)
        .await
        .unwrap();
    assert!(!player.me().await.is_limited);

    moderation::delete_player(&mut connection, uploaded.player_id)
        .await
        .unwrap();
    let missing = moderation::read_player(&mut connection, uploaded.player_id).await;
    assert_eq!(missing.unwrap_err().0, ErrorCode::PlayerNotFound);
    assert!(other.territory(11).await.owners.is_empty());
}

#[sqlx::test(migrations = false)]
async fn a_name_and_password_can_be_reset(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    let player_id = player.me().await.player_id;
    let mut connection = game.pool.acquire().await.unwrap();
    let unnamed = moderation::reset_password(&mut connection, player_id).await;
    assert_eq!(unnamed.unwrap_err().0, ErrorCode::AccountNeeded);
    let account = json!({ "name": "Rude", "password": PASSWORD });
    player
        .send(Method::POST, ACCOUNT_PATH, &account)
        .await
        .assert_ok();

    moderation::rename_player(&mut connection, player_id, "Runner 7")
        .await
        .unwrap();
    let reset = moderation::reset_password(&mut connection, player_id)
        .await
        .unwrap();

    let recovery = json!({
        "name": "Runner 7",
        "recoveryCode": reset.recovery_code,
        "newPassword": "battery staple",
    });
    send(
        &game.server,
        Method::POST,
        ACCOUNT_RECOVERY_PATH,
        None,
        &recovery,
    )
    .await
    .assert_ok();
}

#[sqlx::test(migrations = false)]
async fn reports_are_listed_until_closed(pool: PgPool) {
    let game = Game::new(pool);
    let (reporter, reported) = (game.player().await, game.player().await);
    let player_id = reported.me().await.player_id;
    let report = json!({ "playerId": player_id, "reason": "cheating" });
    reporter
        .send(Method::POST, REPORTS_PATH, &report)
        .await
        .assert_ok();
    let mut connection = game.pool.acquire().await.unwrap();

    let reports = moderation::list_reports(&mut connection, 0).await.unwrap();
    assert_eq!((reports.len(), reports[0].player_id), (1, player_id));
    let report_id = reports[0].report_id;
    moderation::close_report(&mut connection, report_id)
        .await
        .unwrap();

    assert!(
        moderation::list_reports(&mut connection, 0)
            .await
            .unwrap()
            .is_empty()
    );
    let again = moderation::close_report(&mut connection, report_id).await;
    assert_eq!(again.unwrap_err().0, ErrorCode::AlreadyDecided);
}

#[sqlx::test(migrations = false)]
async fn strategic_points_can_be_edited(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    player.me().await;
    let mut connection = game.pool.acquire().await.unwrap();
    let mut change = StrategicPointChange {
        name: " Tower ".to_owned(),
        latitude: 49.2264,
        longitude: 17.6671,
    };

    let point_id = moderation::add_point(&mut connection, &change)
        .await
        .unwrap();
    change.name = "Old tower".to_owned();
    moderation::change_point(&mut connection, point_id, &change)
        .await
        .unwrap();
    assert_eq!(player.places().await.strategic_points[0].name, "Old tower");
    change.latitude = 200.0;
    assert!(
        moderation::add_point(&mut connection, &change)
            .await
            .is_err()
    );

    moderation::remove_point(&mut connection, point_id)
        .await
        .unwrap();
    assert!(
        moderation::list_points(&mut connection)
            .await
            .unwrap()
            .is_empty()
    );
    let again = moderation::remove_point(&mut connection, point_id).await;
    assert_eq!(again.unwrap_err().0, ErrorCode::PointNotFound);
}
