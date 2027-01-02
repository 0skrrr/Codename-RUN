use crate::{panel::Panel, player::Player};
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn player_with_held_run(panel: &Panel) -> (Player, Uuid) {
    let player = Player::with_account(panel, "Aneta").await;
    let path = format!("/players/{}/suspension", player.id);
    let suspended = panel.post(&path, json!({"note": "Strange runs"})).await;
    assert_eq!(suspended.status, StatusCode::NO_CONTENT);
    let run_id = player.upload_run(panel).await;
    assert_eq!(
        player.run_outcome(panel, run_id).await,
        json!(["held", "underReview"])
    );
    (player, run_id)
}

async fn newest_actions(panel: &Panel, count: usize) -> Vec<Value> {
    let log = panel.get("/log").await.body;
    let entries = log.as_array().unwrap();
    entries[..count]
        .iter()
        .map(|entry| json!([entry["action"], entry["target"], entry["note"]]))
        .collect()
}

#[sqlx::test(migrations = false)]
async fn a_held_run_counts_once_it_is_approved(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let (player, run_id) = player_with_held_run(&panel).await;
    let held = panel.get("/held-runs").await.body;
    assert_eq!(held["total"], 1);
    assert_eq!(held["runs"][0]["runId"], run_id.to_string());
    let path = format!("/held-runs/{}/{run_id}", player.id);
    let opened = panel.get(&path).await.body;
    assert!(!opened["points"].as_array().unwrap().is_empty());

    let decision = json!({"decision": "approve", "note": " Looks real "});
    let decided = panel
        .post(&format!("{path}/decision"), decision.clone())
        .await;

    assert_eq!(decided.body["status"], "counted");
    assert_eq!(
        player.run_outcome(&panel, run_id).await,
        json!(["counted", null])
    );
    assert_eq!(panel.get("/held-runs").await.body["total"], 0);
    panel
        .post(&format!("{path}/decision"), decision)
        .await
        .assert_refused(StatusCode::CONFLICT, "alreadyDecided");
    assert_eq!(
        newest_actions(&panel, 3).await,
        [
            json!(["runApproved", "Aneta (#1)", "Looks real"]),
            json!(["heldRunOpened", "Aneta (#1)", ""]),
            json!(["playerSuspended", "Aneta (#1)", "Strange runs"]),
        ]
    );
}

#[sqlx::test(migrations = false)]
async fn a_counted_run_can_be_taken_back(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let player = Player::with_account(&panel, "Aneta").await;
    let run_id = player.upload_run(&panel).await;
    assert_eq!(
        player.run_outcome(&panel, run_id).await,
        json!(["counted", null])
    );
    let player_path = format!("/players/{}", player.id);
    assert!(panel.get(&player_path).await.body["player"]["hexes"].as_i64() > Some(0));

    let path = format!("{player_path}/runs/{run_id}/revocation");
    let revoked = panel.post(&path, json!({"note": ""})).await;

    assert_eq!(revoked.status, StatusCode::NO_CONTENT);
    let detail = panel.get(&player_path).await.body;
    assert_eq!(detail["player"]["hexes"], 0);
    assert_eq!(detail["newestRuns"][0]["result"]["reason"], "revoked");
}

#[sqlx::test(migrations = false)]
async fn a_rejected_run_earns_nothing(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let (player, run_id) = player_with_held_run(&panel).await;
    let path = format!("/held-runs/{}/{run_id}/decision", player.id);

    let decided = panel
        .post(&path, json!({"decision": "reject", "note": ""}))
        .await;

    assert_eq!(decided.body["status"], "rejected");
    assert_eq!(decided.body["claimedHexes"], 0);
}

#[sqlx::test(migrations = false)]
async fn players_are_found_renamed_and_deleted(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let player = Player::with_account(&panel, "Žofie").await;
    Player::with_account(&panel, "Bob").await;
    let found = panel.get("/players?search=%C5%BDOF").await.body;
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["playerId"], player.id);
    let path = format!("/players/{}", player.id);
    let rename = |name: &str| {
        let change = json!({"name": name, "note": "Offensive"});
        let path = format!("{path}/name");
        let panel = &panel;
        async move { panel.call(Method::PUT, &path, change).await }
    };

    rename("bob")
        .await
        .assert_refused(StatusCode::CONFLICT, "nameTaken");
    rename("!")
        .await
        .assert_refused(StatusCode::BAD_REQUEST, "invalidName");
    assert_eq!(rename("Runner").await.status, StatusCode::NO_CONTENT);
    let explanation = json!({"note": ""});
    let deleted = panel.call(Method::DELETE, &path, explanation).await;

    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    panel
        .get(&path)
        .await
        .assert_refused(StatusCode::NOT_FOUND, "notFound");
    assert_eq!(
        newest_actions(&panel, 2).await,
        [
            json!(["playerDeleted", "Runner (#1)", ""]),
            json!(["playerRenamed", "Žofie (#1)", "Offensive"]),
        ]
    );
}

#[sqlx::test(migrations = false)]
async fn a_lost_password_gets_a_new_recovery_code(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let player = Player::with_account(&panel, "Aneta").await;
    let nameless = Player::register(&panel).await;
    let reset = |id: String| {
        let path = format!("/players/{id}/password-reset");
        let panel = &panel;
        async move { panel.post(&path, json!({"note": ""})).await }
    };

    reset(nameless.id)
        .await
        .assert_refused(StatusCode::CONFLICT, "accountNeeded");
    let answer = reset(player.id).await;
    let recovery = json!({
        "name": "Aneta",
        "recoveryCode": answer.body["recoveryCode"],
        "newPassword": "a new walk along the river"
    });

    let stranger = Player::register(&panel).await;
    let recovered = stranger
        .call(&panel, Method::POST, "/account/recovery", recovery)
        .await;
    assert!(recovered.status.is_success(), "{}", recovered.body);
}

#[sqlx::test(migrations = false)]
async fn a_report_is_closed_once(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let reported = Player::with_account(&panel, "Aneta").await;
    let reporter = Player::with_account(&panel, "Bob").await;
    let report = json!({"playerId": reported.id, "reason": "cheating"});
    let sent = reporter
        .call(&panel, Method::POST, "/reports", report)
        .await;
    assert!(sent.status.is_success(), "{}", sent.body);
    let reports = panel.get("/reports").await.body;
    assert_eq!(reports[0]["playerName"], "Aneta");
    let path = format!(
        "/reports/{}/closing",
        reports[0]["reportId"].as_str().unwrap()
    );

    let closed = panel.post(&path, json!({"note": ""})).await;

    assert_eq!(closed.status, StatusCode::NO_CONTENT);
    assert_eq!(panel.get("/reports").await.body, json!([]));
    panel
        .post(&path, json!({"note": ""}))
        .await
        .assert_refused(StatusCode::CONFLICT, "alreadyDecided");
}

#[sqlx::test(migrations = false)]
async fn strategic_points_are_managed(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let castle = json!({"name": "Castle", "latitude": 49.2265, "longitude": 17.6667});
    let added = panel.post("/strategic-points", castle.clone()).await;
    assert_eq!(added.status, StatusCode::CREATED);
    let points = panel.get("/strategic-points").await.body;
    assert_eq!(points[0]["name"], "Castle");
    let path = format!("/strategic-points/{}", points[0]["id"].as_str().unwrap());

    let moved = json!({"name": "Old castle", "latitude": 49.2266, "longitude": 17.6667});
    let changed = panel.call(Method::PUT, &path, moved).await;
    assert_eq!(changed.status, StatusCode::NO_CONTENT);
    let removed = panel.call(Method::DELETE, &path, Value::Null).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);

    panel
        .call(Method::PUT, &path, castle)
        .await
        .assert_refused(StatusCode::NOT_FOUND, "notFound");
    panel
        .post(
            "/strategic-points",
            json!({"name": "", "latitude": 1, "longitude": 1}),
        )
        .await
        .assert_refused(StatusCode::BAD_REQUEST, "invalidName");
}
