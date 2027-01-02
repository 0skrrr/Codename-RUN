#![allow(clippy::unwrap_used)]

mod support;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use codename_run_api_contract::{
    ACCOUNT_NAME_PATH, ACCOUNT_PASSWORD_PATH, ACCOUNT_PATH, ACCOUNT_RECOVERY_PATH,
    CLAIM_WATCH_LINK_PATH, CLIENT_HEADER, CONFIRM_WATCH_LINK_PATH, CreatedAccount, ErrorCode,
    HOLIDAY_PATH, LinkedWatch, ME_PATH, PRIVATE_ZONE_PATH, PrivateZone, REPORTS_PATH, RUNS_PATH,
    RecoveredAccount, SESSIONS_PATH, SignedIn, WATCH_LINKS_PATH, WATCHES_PATH, WatchLink,
    WatchList, watch_path,
};
use serde_json::json;
use sqlx::PgPool;
use support::{Game, Player, answer, hours_ago, recordings::Recording, send};

const PASSWORD: &str = "correct horse";
const OTHER_PASSWORD: &str = "battery staple";

async fn named(game: &Game, name: &str) -> (Player, String) {
    let player = game.player().await;
    let account = json!({ "name": name, "password": PASSWORD });
    let created: CreatedAccount = player
        .send(Method::POST, ACCOUNT_PATH, &account)
        .await
        .assert_ok()
        .json();
    (player, created.recovery_code.0)
}

#[sqlx::test(migrations = false)]
async fn an_account_keeps_the_land_and_opens_it_on_another_phone(pool: PgPool) {
    let game = Game::new(pool);
    let player = game
        .player_who_ran(Recording::square(600.0).starting_at(hours_ago(2.0)))
        .await;
    let account = json!({ "name": "Žofie", "password": PASSWORD });
    player
        .send(Method::POST, ACCOUNT_PATH, &account)
        .await
        .assert_ok();

    let credentials = json!({ "name": "žofie", "password": PASSWORD });
    let signed_in: SignedIn = send(
        &game.server,
        Method::POST,
        SESSIONS_PATH,
        None,
        &credentials,
    )
    .await
    .assert_ok()
    .json();
    let other_phone = game.player_with_token(signed_in.token.0);

    let (here, there) = (player.me().await, other_phone.me().await);
    assert_eq!(here, there);
    assert_eq!(there.name.as_deref(), Some("Žofie"));
    assert!(there.hexes > 0);
    other_phone
        .send(Method::DELETE, SESSIONS_PATH, &())
        .await
        .assert_ok();
    other_phone
        .send(Method::GET, ME_PATH, &())
        .await
        .assert_error(ErrorCode::Unauthorized);
    assert_eq!(player.me().await, here);
}

#[sqlx::test(migrations = false)]
async fn refuses_bad_names_weak_passwords_and_second_accounts(pool: PgPool) {
    let game = Game::new(pool);
    let (player, _) = named(&game, "Aneta").await;
    let other = game.player().await;
    let create = async |player: &Player, name: &str, password: &str| {
        let account = json!({ "name": name, "password": password });
        player.send(Method::POST, ACCOUNT_PATH, &account).await
    };

    create(&other, "ANETA", PASSWORD)
        .await
        .assert_error(ErrorCode::NameTaken);
    create(&other, "<b>", PASSWORD)
        .await
        .assert_error(ErrorCode::InvalidName);
    create(&other, "Bohdan", "short")
        .await
        .assert_error(ErrorCode::WeakPassword);
    create(&other, "Bohdan", "bohdan1234")
        .await
        .assert_error(ErrorCode::WeakPassword);
    create(&player, "Bohdan", PASSWORD)
        .await
        .assert_error(ErrorCode::AccountExists);
    other
        .send(Method::DELETE, SESSIONS_PATH, &())
        .await
        .assert_error(ErrorCode::AccountNeeded);
    other
        .send(Method::PUT, ACCOUNT_NAME_PATH, &json!({ "name": "Bohdan" }))
        .await
        .assert_error(ErrorCode::AccountNeeded);
}

#[sqlx::test(migrations = false)]
async fn guessing_a_password_is_stopped(pool: PgPool) {
    let game = Game::new(pool);
    named(&game, "Aneta").await;
    let sign_in = async |name: &str, password: &str| {
        let credentials = json!({ "name": name, "password": password });
        send(
            &game.server,
            Method::POST,
            SESSIONS_PATH,
            None,
            &credentials,
        )
        .await
    };

    for _ in 0..10 {
        sign_in("Aneta", OTHER_PASSWORD)
            .await
            .assert_error(ErrorCode::WrongCredentials);
    }

    sign_in("Aneta", PASSWORD)
        .await
        .assert_error(ErrorCode::TooManyAttempts);
    sign_in("Nobody", PASSWORD)
        .await
        .assert_error(ErrorCode::WrongCredentials);
}

#[sqlx::test(migrations = false)]
async fn changing_or_recovering_a_password_signs_others_out(pool: PgPool) {
    let game = Game::new(pool);
    let (first, code) = named(&game, "Aneta").await;
    let credentials = json!({ "name": "Aneta", "password": PASSWORD });
    let signed_in: SignedIn = send(
        &game.server,
        Method::POST,
        SESSIONS_PATH,
        None,
        &credentials,
    )
    .await
    .json();
    let second = game.player_with_token(signed_in.token.0);

    let change = json!({ "currentPassword": PASSWORD, "newPassword": OTHER_PASSWORD });
    second
        .send(Method::PUT, ACCOUNT_PASSWORD_PATH, &change)
        .await
        .assert_ok();
    first
        .send(Method::GET, ME_PATH, &())
        .await
        .assert_error(ErrorCode::Unauthorized);

    let recovery = json!({
        "name": "aneta",
        "recoveryCode": code.to_uppercase(),
        "newPassword": "a third password",
    });
    let recover = || {
        send(
            &game.server,
            Method::POST,
            ACCOUNT_RECOVERY_PATH,
            None,
            &recovery,
        )
    };
    let recovered: RecoveredAccount = recover().await.assert_ok().json();
    second
        .send(Method::GET, ME_PATH, &())
        .await
        .assert_error(ErrorCode::Unauthorized);
    let third = game.player_with_token(recovered.token.0);
    assert_eq!(third.me().await.name.as_deref(), Some("Aneta"));
    recover().await.assert_error(ErrorCode::WrongCredentials);
}

#[sqlx::test(migrations = false)]
async fn deleting_an_account_removes_everything(pool: PgPool) {
    let game = Game::new(pool);
    let (player, _) = named(&game, "Aneta").await;
    player
        .run(Recording::square(600.0).starting_at(hours_ago(2.0)))
        .await;
    let other = game.player().await;

    player
        .send(Method::DELETE, ACCOUNT_PATH, &json!({}))
        .await
        .assert_error(ErrorCode::WrongCredentials);
    player
        .send(
            Method::DELETE,
            ACCOUNT_PATH,
            &json!({ "password": PASSWORD }),
        )
        .await
        .assert_ok();

    assert!(other.territory(11).await.owners.is_empty());
    for table in [
        "runs",
        "run_results",
        "accepted_runs",
        "hex_visits",
        "hex_changes",
    ] {
        let rows: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&game.pool)
                .await
                .unwrap();
        assert_eq!(rows, 0, "{table}");
    }
}

#[sqlx::test(migrations = false)]
async fn a_private_zone_leaves_no_trace(pool: PgPool) {
    let game = Game::new(pool);
    let player = game
        .player_who_ran(Recording::square(900.0).starting_at(hours_ago(30.0)))
        .await;
    let before = player.me().await.hexes;
    let (latitude, longitude) = support::recordings::CENTER;
    let home = json!({ "latitude": latitude, "longitude": longitude, "radiusMeters": 300.0 });

    let zone: PrivateZone = player
        .send(Method::PUT, PRIVATE_ZONE_PATH, &home)
        .await
        .assert_ok()
        .json();

    let after = player.me().await;
    assert!(after.hexes < before);
    assert_eq!(after.private_zone, Some(zone));
    player
        .run(Recording::square(900.0).starting_at(hours_ago(3.0)))
        .await;
    assert_eq!(player.me().await.hexes, after.hexes);
    let too_large = json!({ "latitude": latitude, "longitude": longitude, "radiusMeters": 9e9 });
    player
        .send(Method::PUT, PRIVATE_ZONE_PATH, &too_large)
        .await
        .assert_error(ErrorCode::InvalidRequest);
}

#[sqlx::test(migrations = false)]
async fn a_holiday_pauses_fading_and_has_a_yearly_limit(pool: PgPool) {
    let game = Game::new(pool);
    let player = game
        .player_who_ran(Recording::square(600.0).starting_at(hours_ago(2.0)))
        .await;
    let before = player.me().await.hexes;
    let start = async |days: i64| {
        player
            .send(Method::POST, HOLIDAY_PATH, &json!({ "days": days }))
            .await
    };

    start(31).await.assert_error(ErrorCode::NoHolidayLeft);
    start(0).await.assert_error(ErrorCode::InvalidRequest);
    start(10).await.assert_ok();
    start(1).await.assert_error(ErrorCode::TooEarly);
    game.sql("UPDATE hexes SET fades_at = now() - interval '1 day'")
        .await;
    game.advance().await;
    assert_eq!(player.me().await.hexes, before);

    game.sql("UPDATE holidays SET starts_at = now() - interval '5 days'")
        .await;
    player
        .send(Method::DELETE, HOLIDAY_PATH, &())
        .await
        .assert_ok();
    game.advance().await;
    assert_eq!(player.me().await.hexes, before);
    assert_eq!(player.me().await.holiday.ends_at_ms, None);
}

#[sqlx::test(migrations = false)]
async fn a_linked_watch_can_send_runs_and_nothing_else(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    let link: WatchLink = send(&game.server, Method::POST, WATCH_LINKS_PATH, None, &())
        .await
        .assert_ok()
        .json();
    let secret = json!({ "linkSecret": link.link_secret });
    let claim = || {
        send(
            &game.server,
            Method::POST,
            CLAIM_WATCH_LINK_PATH,
            None,
            &secret,
        )
    };

    assert_eq!(claim().await.status, StatusCode::ACCEPTED);
    player
        .send(
            Method::POST,
            CONFIRM_WATCH_LINK_PATH,
            &json!({ "code": "WRONG22" }),
        )
        .await
        .assert_error(ErrorCode::LinkExpired);
    let code = json!({ "code": link.code.to_lowercase() });
    player
        .send(Method::POST, CONFIRM_WATCH_LINK_PATH, &code)
        .await
        .assert_ok();
    let linked: LinkedWatch = claim().await.assert_ok().json();
    claim().await.assert_error(ErrorCode::LinkExpired);

    let watch = game.player_with_token(linked.token.0);
    let result = watch
        .run(Recording::square(600.0).starting_at(hours_ago(2.0)))
        .await;
    assert_eq!(
        i64::from(result.claimed_hexes + result.loop_hexes),
        player.me().await.hexes
    );
    for path in [ME_PATH, RUNS_PATH, WATCHES_PATH] {
        watch
            .send(Method::GET, path, &())
            .await
            .assert_error(ErrorCode::Unauthorized);
    }

    let watches: WatchList = player.get(WATCHES_PATH).await;
    let watch_id = watches.watches[0].watch_id;
    player
        .send(Method::DELETE, &watch_path(watch_id), &())
        .await
        .assert_ok();
    watch
        .send(
            Method::PUT,
            "/v1/runs/00000000-0000-0000-0000-000000000001",
            &(),
        )
        .await
        .assert_error(ErrorCode::Unauthorized);
}

#[sqlx::test(migrations = false)]
async fn game_requests_need_a_supported_app(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    for client in [
        None,
        Some("android/0.0.0"),
        Some("toaster/9.0.0"),
        Some("android"),
    ] {
        let mut request =
            Request::get(ME_PATH).header(header::AUTHORIZATION, format!("Bearer {}", player.token));
        if let Some(client) = client {
            request = request.header(CLIENT_HEADER, client);
        }
        answer(&game.server, request.body(Body::empty()).unwrap())
            .await
            .assert_error(ErrorCode::UpdateRequired);
    }
}

#[sqlx::test(migrations = false)]
async fn players_can_report_each_other_but_not_themselves(pool: PgPool) {
    let game = Game::new(pool);
    let (player, other) = (game.player().await, game.player().await);
    let report = async |player_id| {
        let report = json!({ "playerId": player_id, "reason": "cheating" });
        player.send(Method::POST, REPORTS_PATH, &report).await
    };

    let other_id = other.me().await.player_id;
    report(other_id).await.assert_ok();
    report(other_id).await.assert_ok();
    report(player.me().await.player_id)
        .await
        .assert_error(ErrorCode::InvalidRequest);

    let reports: i64 = sqlx::query_scalar("SELECT count(*) FROM player_reports")
        .fetch_one(&game.pool)
        .await
        .unwrap();
    assert_eq!(reports, 1);
}
