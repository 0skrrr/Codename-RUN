use crate::shared::{api_error::ApiError, positions::hex_from_number};
use codename_run_api_contract::PlayerId;
use codename_run_game_rules::{GameRules, TradeRules, runner_shares};
use h3o::CellIndex;
use sqlx::{FromRow, PgConnection};
use std::collections::HashMap;
use uuid::Uuid;

const DELIVERIES_AT_A_TIME: i64 = 200;
const PERCENT: i64 = 100;

const KEEP_CAPACITY: &str =
    "UPDATE trade_hexes SET fades_at = now() + make_interval(days => $1) WHERE fades_at <= now()";
const REMOVE_WEAKEST: &str = "
    WITH removed AS (
        DELETE FROM trade_hexes WHERE fades_at <= now() AND capacity <= $1 RETURNING hex
    )
    DELETE FROM trade_runners USING removed WHERE trade_runners.hex = removed.hex
";
const LOSE_CAPACITY: &str = "
    UPDATE trade_hexes
    SET capacity = capacity - $1, fades_at = now() + make_interval(days => $2)
    WHERE fades_at <= now()
";
const ARRIVED: &str = "
    UPDATE shipments SET delivered_at = now()
    FROM trade_routes
    WHERE trade_routes.id = shipments.route_id AND shipments.id IN (
        SELECT id FROM shipments
        WHERE delivered_at IS NULL AND arrives_at <= now()
        ORDER BY arrives_at LIMIT $1
    )
    RETURNING shipments.route_id, shipments.amount, trade_routes.player_id,
        trade_routes.destination_player_id
";
const RUNNERS_OF_ROUTE: &str = "
    SELECT runner.hex, runner.player_id, runner.runs
    FROM trade_routes route JOIN trade_runners runner ON runner.hex = ANY(route.hexes)
    WHERE route.id = $1
";
const RECEIVE_GOODS: &str =
    "UPDATE players SET goods = greatest(goods, least(goods + $2, $3)) WHERE id = $1";
const COUNT_DELIVERY: &str =
    "UPDATE players SET delivered_goods = delivered_goods + $2 WHERE id = $1";
const PRODUCE: &str = "
    UPDATE players
    SET goods = CASE WHEN $1 AND NOT EXISTS (
            SELECT 1 FROM holidays
            WHERE holidays.player_id = players.id AND NOT holidays.is_settled
        )
        THEN greatest(goods, least(
            goods + held.hexes * $2
                * extract(epoch FROM now() - goods_counted_at)::double precision / 86400,
            $3
        ))
        ELSE goods END,
        goods_counted_at = now()
    FROM (
        SELECT bases.player_id, count(hexes.hex)::double precision AS hexes
        FROM bases LEFT JOIN hexes ON hexes.owner_id = bases.player_id
        GROUP BY bases.player_id
    ) held
    WHERE held.player_id = players.id
";

#[derive(FromRow)]
struct Delivery {
    route_id: Uuid,
    amount: i64,
    player_id: PlayerId,
    destination_player_id: Option<PlayerId>,
}

pub async fn fade(connection: &mut PgConnection, rules: &TradeRules) -> Result<(), ApiError> {
    let days = i32::try_from(rules.fade_days).map_err(ApiError::unavailable)?;
    if !rules.is_on {
        sqlx::query(KEEP_CAPACITY)
            .bind(days)
            .execute(connection)
            .await?;
        return Ok(());
    }
    sqlx::query(REMOVE_WEAKEST)
        .bind(rules.capacity_per_run)
        .execute(&mut *connection)
        .await?;
    sqlx::query(LOSE_CAPACITY)
        .bind(rules.capacity_per_run)
        .bind(days)
        .execute(connection)
        .await?;
    Ok(())
}

pub async fn produce_goods(
    connection: &mut PgConnection,
    rules: &GameRules,
) -> Result<(), ApiError> {
    sqlx::query(PRODUCE)
        .bind(rules.trade.is_on)
        .bind(rules.trade.goods_per_hex_per_day)
        .bind(rules.trade.storage_limit as f64)
        .execute(connection)
        .await?;
    Ok(())
}

pub async fn deliver_arrived(
    connection: &mut PgConnection,
    rules: &TradeRules,
) -> Result<(), ApiError> {
    let deliveries: Vec<Delivery> = sqlx::query_as(ARRIVED)
        .bind(DELIVERIES_AT_A_TIME)
        .fetch_all(&mut *connection)
        .await?;
    for delivery in deliveries {
        deliver(connection, &delivery, rules).await?;
    }
    Ok(())
}

async fn deliver(
    connection: &mut PgConnection,
    delivery: &Delivery,
    rules: &TradeRules,
) -> Result<(), ApiError> {
    let for_runners = delivery.amount * rules.runner_share_percent / PERCENT;
    let reward = delivery.amount * rules.sender_reward_percent / PERCENT;
    let runners = runners_of(connection, delivery.route_id).await?;
    let mut received: Vec<(PlayerId, i64)> =
        runner_shares(for_runners, &runners).into_iter().collect();
    received.push((delivery.player_id, reward));
    received.extend(
        delivery
            .destination_player_id
            .map(|player_id| (player_id, delivery.amount - for_runners)),
    );
    for (player_id, amount) in received {
        sqlx::query(RECEIVE_GOODS)
            .bind(player_id)
            .bind(amount as f64)
            .bind(rules.storage_limit as f64)
            .execute(&mut *connection)
            .await?;
    }
    sqlx::query(COUNT_DELIVERY)
        .bind(delivery.player_id)
        .bind(delivery.amount)
        .execute(connection)
        .await?;
    Ok(())
}

async fn runners_of(
    connection: &mut PgConnection,
    route_id: Uuid,
) -> Result<HashMap<CellIndex, Vec<(PlayerId, i64)>>, ApiError> {
    let rows: Vec<(i64, PlayerId, i64)> = sqlx::query_as(RUNNERS_OF_ROUTE)
        .bind(route_id)
        .fetch_all(connection)
        .await?;
    let mut runners: HashMap<CellIndex, Vec<(PlayerId, i64)>> = HashMap::new();
    for (hex, player_id, runs) in rows {
        runners
            .entry(hex_from_number(hex)?)
            .or_default()
            .push((player_id, runs));
    }
    Ok(runners)
}
