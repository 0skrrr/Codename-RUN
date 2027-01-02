#![allow(clippy::unwrap_used)]

mod support;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use codename_run_api_contract::{
    CLIENT_HEADER, ErrorCode, HexDetail, RUNS_PATH, RunList, RunReason, RunStatus, STANDINGS_PATH,
    Standings, TERRITORY_PATH, hex_path,
};
use serde_json::json;
use sqlx::PgPool;
use support::{Game, answer, hours_ago, recordings::Recording, territory_path};

fn square(hours: f64) -> Recording {
    Recording::square(700.0).starting_at(hours_ago(hours))
}

#[sqlx::test(migrations = false)]
async fn a_run_claims_its_path_and_the_inside_of_a_loop(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;

    let result = player.run(square(2.0)).await;

    assert_eq!((result.status, result.reason), (RunStatus::Counted, None));
    assert!(
        result.claimed_hexes > 50 && result.loop_hexes > 100,
        "{result:?}"
    );
    let strengths = player.strengths().await;
    assert_eq!(
        strengths.len() as i32,
        result.claimed_hexes + result.loop_hexes
    );
    assert!(strengths.iter().all(|strength| *strength == 100));
    let listed: RunList = player.get(RUNS_PATH).await;
    assert_eq!(listed.runs[0].result.as_ref(), Some(&result));
}

#[sqlx::test(migrations = false)]
async fn a_loop_fills_no_more_than_the_live_limit(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    player.me().await;
    game.change_settings(json!({ "rules.loops.maxHexes": 50 }))
        .await;

    assert_eq!(player.run(square(2.0)).await.loop_hexes, 50);
}

#[sqlx::test(migrations = false)]
async fn laps_on_one_day_count_once_and_the_next_day_strengthens(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    let first = player.run(square(30.0)).await;
    let same_day = player.run(square(25.0).at_kmh(10.6)).await;
    let next_day = player.run(square(4.0).at_kmh(11.2)).await;

    assert_eq!(same_day.strengthened_hexes + same_day.claimed_hexes, 0);
    let on_path = first.claimed_hexes;
    assert!(
        (next_day.strengthened_hexes - on_path).abs() <= on_path / 10,
        "{next_day:?}"
    );
    assert!(player.strengths().await.contains(&200));
}

#[sqlx::test(migrations = false)]
async fn a_rival_wears_land_down_before_taking_it(pool: PgPool) {
    let game = Game::new(pool);
    let owner = game.player().await;
    owner.run(square(46.0)).await;
    owner.run(square(25.0).at_kmh(10.6)).await;
    let rival = game.player().await;

    let first = rival.run(square(24.0).at_kmh(11.2)).await;
    let second = rival.run(square(2.0).at_kmh(9.4)).await;

    assert!(
        first.weakened_hexes > 40 && first.taken_hexes < 15,
        "{first:?}"
    );
    assert!(second.taken_hexes > 40, "{second:?}");
    assert_eq!(first.loop_hexes, 0);
    assert!(rival.me().await.hexes >= i64::from(second.taken_hexes));
}

#[sqlx::test(migrations = false)]
async fn a_ride_needs_three_passes_for_fresh_land(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    let ride = |hours, kmh| square(hours).riding().at_kmh(kmh);

    let first = player.run(ride(46.0, 18.0)).await;
    let second = player.run(ride(25.0, 19.0)).await;
    assert!(first.started_hexes > 100, "{first:?}");
    assert_eq!(second.claimed_hexes, 0);
    assert_eq!(player.me().await.hexes, 0);

    let third = player.run(ride(4.0, 20.0)).await;
    assert!(
        third.claimed_hexes > 40 && third.loop_hexes > 40,
        "{third:?}"
    );
}

#[sqlx::test(migrations = false)]
async fn unvisited_land_fades_unless_it_is_near_the_base(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;
    player
        .run(Recording::square(1250.0).starting_at(hours_ago(2.0)))
        .await;
    let before = player.me().await.hexes;
    game.sql(
        "INSERT INTO bases (player_id, hex, position)
         SELECT owner_id, hex, center FROM hexes ORDER BY center[0] LIMIT 1",
    )
    .await;

    game.sql("UPDATE hexes SET fades_at = now()").await;
    game.advance().await;

    let after = player.me().await.hexes;
    assert!(after > 50 && after < before / 2, "{after} of {before}");
}

#[sqlx::test(migrations = false)]
async fn fading_can_be_switched_off(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player_who_ran(square(2.0)).await;
    let before = player.me().await.hexes;
    game.change_settings(json!({ "rules.fading.isOn": false }))
        .await;
    game.sql("UPDATE hexes SET fades_at = now()").await;

    game.advance().await;
    game.change_settings(json!({})).await;
    game.advance().await;

    assert_eq!(player.me().await.hexes, before);
}

#[sqlx::test(migrations = false)]
async fn others_see_land_but_not_when_someone_ran(pool: PgPool) {
    let game = Game::new(pool);
    let owner = game.player_who_ran(square(2.0)).await;
    let other = game.player().await;
    let hex = owner.territory(11).await.owners[0].hexes[0].0.clone();

    let mine: HexDetail = owner.get(&hex_path(&hex)).await;
    let theirs: HexDetail = other.get(&hex_path(&hex)).await;

    assert!(mine.fades_at_ms.is_some() && mine.owner.unwrap().is_me);
    assert!(theirs.fades_at_ms.is_none() && !theirs.owner.unwrap().is_me);
    other
        .send(Method::GET, &hex_path("nonsense"), &())
        .await
        .assert_error(ErrorCode::HexNotFound);
}

#[sqlx::test(migrations = false)]
async fn zoomed_out_areas_show_who_holds_most(pool: PgPool) {
    let game = Game::new(pool);
    let large = game.player_who_ran(square(3.0)).await;
    game.player_who_ran(
        Recording::along(&[(-900.0, 0.0), (200.0, 0.0)]).starting_at(hours_ago(2.0)),
    )
    .await;

    for resolution in [7, 9] {
        let territory = large.territory(resolution).await;
        let hexes: i32 = territory
            .owners
            .iter()
            .filter(|owner| owner.owner.is_me)
            .flat_map(|owner| &owner.hexes)
            .map(|hex| hex.1)
            .sum();
        assert!(i64::from(hexes) <= large.me().await.hexes && hexes > 100);
    }
}

#[sqlx::test(migrations = false)]
async fn an_unchanged_map_is_not_sent_again(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player_who_ran(square(30.0)).await;
    let ask = async |known: &str| {
        let request = Request::get(territory_path(11))
            .header(header::AUTHORIZATION, format!("Bearer {}", player.token))
            .header(CLIENT_HEADER, "android/0.0.1")
            .header(header::IF_NONE_MATCH, known)
            .body(Body::empty())
            .unwrap();
        answer(&game.server, request).await
    };

    let first = ask("").await;
    let version = first.headers[header::ETAG].to_str().unwrap().to_owned();
    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(ask(&version).await.status, StatusCode::NOT_MODIFIED);

    player.run(square(2.0).at_kmh(10.6)).await;
    assert_eq!(ask(&version).await.status, StatusCode::OK);
}

#[sqlx::test(migrations = false)]
async fn refuses_boxes_that_are_too_large_or_invalid(pool: PgPool) {
    let player = Game::new(pool).player().await;
    let ask = async |query: &str| {
        let path = format!("{TERRITORY_PATH}?{query}");
        player.send(Method::GET, &path, &()).await
    };

    ask("west=17&south=49&east=18&north=49.1&resolution=11")
        .await
        .assert_error(ErrorCode::AreaTooLarge);
    for query in [
        "west=18&south=49&east=17&north=50&resolution=7",
        "west=17&south=49&east=17.1&north=49.1&resolution=12",
        "west=NaN&south=49&east=17.1&north=49.1&resolution=11",
        "west=17",
    ] {
        ask(query).await.assert_error(ErrorCode::InvalidRequest);
    }
}

#[sqlx::test(migrations = false)]
async fn standings_rank_players_by_score(pool: PgPool) {
    let game = Game::new(pool);
    let large = game.player_who_ran(square(3.0)).await;
    let small = game
        .player_who_ran(
            Recording::along(&[(2000.0, 0.0), (3500.0, 0.0)]).starting_at(hours_ago(2.0)),
        )
        .await;
    let idle = game.player().await;

    let standings: Standings = small.get(STANDINGS_PATH).await;

    assert_eq!(standings.top.len(), 2);
    assert_eq!(standings.top[0].player.number, large.me().await.number);
    assert_eq!(standings.me.unwrap().rank, 2);
    assert_eq!(small.me().await.rank, Some(2));
    assert_eq!(idle.me().await.rank, None);
}

#[sqlx::test(migrations = false)]
async fn a_short_run_is_kept_but_claims_nothing(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;

    let result = player
        .run(Recording::along(&[(0.0, 0.0), (800.0, 0.0)]).starting_at(hours_ago(1.0)))
        .await;

    assert_eq!(result.status, RunStatus::Rejected);
    assert_eq!(result.reason, Some(RunReason::TooShort));
    assert_eq!(player.me().await.hexes, 0);
}
