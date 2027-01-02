#![allow(clippy::unwrap_used)]

mod support;

use axum::http::Method;
use codename_run_api_contract::{
    BASE_PATH, ErrorCode, RunReason, SHIPMENTS_PATH, TradeDestination, trade_route_path,
};
use h3o::{CellIndex, LatLng, Resolution};
use serde_json::json;
use sqlx::PgPool;
use support::{
    Answer, Game, Player, hours_ago,
    recordings::{Recording, position},
};

const RIVAL_AT: (f64, f64) = (2000.0, 0.0);

fn hex(x: f64, y: f64) -> CellIndex {
    let (latitude, longitude) = position(x, y);
    LatLng::new(latitude, longitude)
        .unwrap()
        .to_cell(Resolution::Eleven)
}

async fn place_base(player: &Player, x: f64, y: f64) -> Answer {
    let base = json!({ "hex": hex(x, y).to_string() });
    player.send(Method::PUT, BASE_PATH, &base).await
}

async fn two_bases(game: &Game) -> (Player, Player) {
    let mut players = Vec::new();
    for (x, y) in [(0.0, 0.0), RIVAL_AT] {
        let player = game
            .player_who_ran(Recording::square_at((x, y), 700.0).starting_at(hours_ago(40.0)))
            .await;
        place_base(&player, x, y).await.assert_ok();
        players.push(player);
    }
    let rival = players.pop().unwrap();
    (players.pop().unwrap(), rival)
}

fn between_bases(hours: f64) -> Recording {
    Recording::along(&[(0.0, 0.0), RIVAL_AT])
        .starting_at(hours_ago(hours))
        .on_trade_route()
}

async fn ship(player: &Player, amount: i64) -> Answer {
    let route_id = player.trade().await.routes[0].route_id;
    let shipment = json!({ "routeId": route_id, "amount": amount });
    player.send(Method::POST, SHIPMENTS_PATH, &shipment).await
}

#[sqlx::test(migrations = false)]
async fn a_base_needs_enough_own_land_and_stays_for_a_week(pool: PgPool) {
    let game = Game::new(pool);
    let small = game
        .player_who_ran(
            Recording::along(&[(5000.0, 0.0), (6200.0, 0.0)]).starting_at(hours_ago(3.0)),
        )
        .await;
    let large = game
        .player_who_ran(Recording::square(700.0).starting_at(hours_ago(2.0)))
        .await;

    place_base(&small, 5500.0, 0.0)
        .await
        .assert_error(ErrorCode::TooFewHexes);
    place_base(&large, 5500.0, 0.0)
        .await
        .assert_error(ErrorCode::NotYourHex);
    place_base(&large, 300.0, 300.0).await.assert_ok();
    place_base(&large, 0.0, 0.0)
        .await
        .assert_error(ErrorCode::TooEarly);

    let bases = small.places().await.bases;
    assert_eq!(bases.len(), 1);
    assert_eq!(bases[0].hex, hex(300.0, 300.0).to_string());
}

#[sqlx::test(migrations = false)]
async fn a_rival_cannot_take_the_base_hex(pool: PgPool) {
    let game = Game::new(pool);
    let owner = game
        .player_who_ran(Recording::square(700.0).starting_at(hours_ago(30.0)))
        .await;
    place_base(&owner, 0.0, 0.0).await.assert_ok();
    let before = owner.me().await.hexes;

    let rival = game
        .player_who_ran(
            Recording::along(&[(-800.0, 0.0), (650.0, 0.0)]).starting_at(hours_ago(2.0)),
        )
        .await;

    assert!(rival.me().await.hexes > 15);
    assert!(owner.me().await.hexes < before);
    assert_eq!(owner.places().await.bases.len(), 1);
    let owners = owner.territory(11).await.owners;
    let mine = owners.iter().find(|owner| owner.owner.is_me).unwrap();
    assert!(
        mine.hexes
            .iter()
            .any(|held| held.0 == hex(0.0, 0.0).to_string())
    );
}

#[sqlx::test(migrations = false)]
async fn a_run_between_bases_builds_a_route_and_repeating_it_widens_it(pool: PgPool) {
    let game = Game::new(pool);
    let (player, rival) = two_bases(&game).await;

    let first = player.run(between_bases(30.0)).await;
    let built = player.trade().await.routes;
    let second = player.run(between_bases(5.0).at_kmh(10.8)).await;
    let widened = player.trade().await.routes;

    assert!(
        first.trade_route_id.is_some() && first.claimed_hexes == 0,
        "{first:?}"
    );
    assert_eq!(second.trade_route_id, first.trade_route_id);
    assert_eq!((built.len(), widened.len()), (1, 1));
    assert_eq!(built[0].capacity_per_day, 200);
    assert_eq!(widened[0].capacity_per_day, 400);
    let rival_number = rival.me().await.number;
    assert!(matches!(
        &widened[0].destination,
        TradeDestination::Base { owner } if owner.number == rival_number
    ));
    assert!(rival.trade().await.routes.is_empty());
}

#[sqlx::test(migrations = false)]
async fn the_narrowest_part_limits_the_route(pool: PgPool) {
    let game = Game::new(pool);
    let (player, rival) = two_bases(&game).await;
    player.run(between_bases(30.0)).await;

    let helped = rival
        .run(
            Recording::along(&[(0.0, 0.0), (1200.0, 0.0)])
                .starting_at(hours_ago(5.0))
                .at_kmh(10.8)
                .on_trade_route(),
        )
        .await;

    assert!(helped.trade_route_id.is_none() && helped.strengthened_route_hexes > 20);
    let route = &player.trade().await.routes[0];
    assert_eq!(route.capacity_per_day, 200);
    assert!(route.hexes.iter().any(|hex| hex.1 == 400));
}

#[sqlx::test(migrations = false)]
async fn a_trade_run_that_leads_nowhere_counts_for_nothing(pool: PgPool) {
    let game = Game::new(pool);
    let player = game.player().await;

    let result = player.run(between_bases(5.0)).await;

    assert_eq!(result.reason, Some(RunReason::NoTradeRoute));
}

#[sqlx::test(migrations = false)]
async fn land_produces_goods_for_a_base_up_to_its_storage(pool: PgPool) {
    let game = Game::new(pool);
    let (player, _) = two_bases(&game).await;
    let hexes = player.me().await.hexes;
    assert_eq!(player.trade().await.goods_per_day, hexes);

    game.sql("UPDATE players SET goods_counted_at = now() - interval '2 days'")
        .await;
    game.advance().await;
    assert!((player.trade().await.goods - 2 * hexes).abs() <= 1);

    game.sql("UPDATE players SET goods_counted_at = now() - interval '900 days'")
        .await;
    game.advance().await;
    assert_eq!(player.trade().await.goods, 5000);
}

#[sqlx::test(migrations = false)]
async fn a_shipment_travels_and_pays_everyone(pool: PgPool) {
    let game = Game::new(pool);
    let (player, rival) = two_bases(&game).await;
    player.run(between_bases(30.0)).await;
    ship(&player, 150)
        .await
        .assert_error(ErrorCode::NotEnoughGoods);
    game.sql("UPDATE players SET goods = 1000, goods_counted_at = now()")
        .await;

    ship(&player, 50)
        .await
        .assert_error(ErrorCode::ShipmentTooSmall);
    ship(&player, 150).await.assert_ok();
    ship(&player, 100)
        .await
        .assert_error(ErrorCode::OverCapacity);
    let on_the_way = player.trade().await;
    let shipment = &on_the_way.shipments[0];
    let hours = (shipment.arrives_at_ms - shipment.departed_at_ms) as f64 / 3_600_000.0;
    assert!((hours - 2.0).abs() < 0.1, "{hours}");
    assert_eq!(on_the_way.goods, 850);

    game.sql("UPDATE shipments SET arrives_at = now()").await;
    game.advance().await;

    assert!(player.trade().await.shipments.is_empty());
    let (sender, receiver) = (player.trade().await.goods, rival.trade().await.goods);
    assert!((sender - (850 + 75 + 15)).abs() <= 1, "{sender}");
    assert!((receiver - (1000 + 135)).abs() <= 1, "{receiver}");
    game.advance().await;
    assert!((player.trade().await.goods - sender).abs() <= 1);
}

#[sqlx::test(migrations = false)]
async fn closing_a_route_returns_goods_on_the_way(pool: PgPool) {
    let game = Game::new(pool);
    let (player, rival) = two_bases(&game).await;
    player.run(between_bases(30.0)).await;
    game.sql("UPDATE players SET goods = 1000, goods_counted_at = now()")
        .await;
    ship(&player, 150).await.assert_ok();
    let path = trade_route_path(player.trade().await.routes[0].route_id);

    rival
        .send(Method::DELETE, &path, &())
        .await
        .assert_error(ErrorCode::RouteNotFound);
    player.send(Method::DELETE, &path, &()).await.assert_ok();

    let trade = player.trade().await;
    assert_eq!(trade.goods, 1000);
    assert!(trade.routes.is_empty() && trade.shipments.is_empty());
}

#[sqlx::test(migrations = false)]
async fn unused_routes_lose_capacity(pool: PgPool) {
    let game = Game::new(pool);
    let (player, _) = two_bases(&game).await;
    player.run(between_bases(30.0)).await;

    game.sql("UPDATE trade_hexes SET fades_at = now()").await;
    game.advance().await;

    assert_eq!(player.trade().await.routes[0].capacity_per_day, 0);
}

#[sqlx::test(migrations = false)]
async fn strategic_points_are_won_by_visiting(pool: PgPool) {
    let game = Game::new(pool);
    let (owner, rival) = (game.player().await, game.player().await);
    owner.me().await;
    let (longitude, latitude) = {
        let (latitude, longitude) = position(600.0, 10.0);
        (longitude, latitude)
    };
    sqlx::query("INSERT INTO strategic_points (name, position) VALUES ('Tower', point($1, $2))")
        .bind(longitude)
        .bind(latitude)
        .execute(&game.pool)
        .await
        .unwrap();
    let pass = |hours, kmh| {
        Recording::along(&[(0.0, 0.0), (1300.0, 0.0)])
            .starting_at(hours_ago(hours))
            .at_kmh(kmh)
    };

    assert_eq!(owner.run(pass(46.0, 9.0)).await.visited_points, 1);
    assert_eq!(owner.run(pass(44.0, 9.7)).await.visited_points, 0);
    owner.run(pass(25.0, 10.4)).await;
    assert_eq!(rival.places().await.strategic_points[0].level, 2);
    rival.run(pass(24.0, 11.1)).await;
    assert!(
        owner.places().await.strategic_points[0]
            .owner
            .as_ref()
            .unwrap()
            .is_me
    );
    rival.run(pass(2.0, 11.8)).await;

    let point = rival.places().await.strategic_points.remove(0);
    assert!(point.owner.unwrap().is_me);
    assert_eq!(point.level, 1);
    assert_eq!(rival.me().await.strategic_points, 1);
}
