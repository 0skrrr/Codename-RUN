use crate::{
    features::{bases, players::Zone, scoring::ScoredRun, strategic_points},
    shared::{
        api_error::ApiError,
        positions::{center_of, hex_from_number, hex_to_number},
    },
};
use codename_run_api_contract::PlayerId;
use codename_run_game_rules::{MS_PER_DAY, MS_PER_HOUR, hexes_along, is_same_route};
use h3o::{CellIndex, LatLng};
use sqlx::{FromRow, PgConnection};
use std::collections::HashSet;
use uuid::Uuid;

const MAX_ROUTE_GAP_METERS: f64 = 200.0;
const PERCENT: i64 = 100;

const TRADE_HEXES: &str = "SELECT hex FROM trade_hexes WHERE hex = ANY($1)";
const ROUTES_OF_PLAYER: &str = "
    SELECT id, destination_player_id, destination_point_id, hexes
    FROM trade_routes WHERE player_id = $1
";
const INSERT_ROUTE: &str = "
    INSERT INTO trade_routes
        (player_id, destination_player_id, destination_point_id, hexes, length_meters)
    VALUES ($1, $2, $3, $4, $5)
    RETURNING id
";
const STRENGTHEN: &str = "
    WITH rested AS (
        INSERT INTO trade_runners AS runner (hex, player_id, runs, visited_at)
        SELECT hex, $2, 1, to_timestamp($3 / 1000.0) FROM unnest($1::bigint[]) AS hex
        ON CONFLICT (hex, player_id) DO UPDATE
        SET runs = runner.runs + 1,
            visited_at = greatest(runner.visited_at, excluded.visited_at)
        WHERE abs(extract(epoch FROM runner.visited_at) * 1000 - $3) >= $4
        RETURNING hex
    )
    INSERT INTO trade_hexes AS known (hex, capacity, fades_at)
    SELECT hex, least($5, $6), to_timestamp($7 / 1000.0) FROM rested
    ON CONFLICT (hex) DO UPDATE
    SET capacity = least(known.capacity + $5, $6),
        fades_at = greatest(known.fades_at, excluded.fades_at)
";

pub struct TradeOutcome {
    pub route_id: Option<Uuid>,
    pub strengthened_hexes: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Destination {
    Player(PlayerId),
    Point(Uuid),
}

#[derive(FromRow)]
struct RouteRow {
    id: Uuid,
    destination_player_id: Option<PlayerId>,
    destination_point_id: Option<Uuid>,
    hexes: Vec<i64>,
}

impl RouteRow {
    fn leads_to(&self, destination: Destination) -> bool {
        match destination {
            Destination::Player(id) => self.destination_player_id == Some(id),
            Destination::Point(id) => self.destination_point_id == Some(id),
        }
    }

    fn cells(&self) -> Result<Vec<CellIndex>, ApiError> {
        self.hexes.iter().map(|hex| hex_from_number(*hex)).collect()
    }
}

pub async fn run_trade_route(
    connection: &mut PgConnection,
    scored: &ScoredRun<'_>,
    zone: Option<&Zone>,
) -> Result<Option<TradeOutcome>, ApiError> {
    let mut path: Vec<CellIndex> = scored
        .path
        .iter()
        .filter(|hex| zone.is_none_or(|zone| !zone.contains(center_of(**hex))))
        .copied()
        .collect();
    let connected = connected_ends(connection, scored).await?;
    if connected.is_some_and(|(_, is_reversed)| is_reversed) {
        path.reverse();
    }
    let mut strengthened = known_trade_hexes_along(connection, &path).await?;
    let route_id = match connected {
        Some((destination, _)) => {
            let route = find_or_build(connection, scored, destination, &path).await?;
            route.map(|(id, hexes)| {
                strengthened.extend(hexes_along(&path, hexes.iter()));
                id
            })
        }
        None => None,
    };
    if strengthened.is_empty() {
        return Ok(None);
    }
    let strengthened_hexes = strengthen(connection, scored, strengthened).await?;
    Ok(Some(TradeOutcome {
        route_id,
        strengthened_hexes,
    }))
}

async fn connected_ends(
    connection: &mut PgConnection,
    scored: &ScoredRun<'_>,
) -> Result<Option<(Destination, bool)>, ApiError> {
    let Some((first, last)) = unbroken_ends(scored) else {
        return Ok(None);
    };
    let Some(base) = bases::position_of(connection, scored.player_id).await? else {
        return Ok(None);
    };
    let max_meters = scored.rules.trade.end_distance_meters;
    for (start, end, is_reversed) in [(first, last, false), (last, first, true)] {
        if base.distance_m(start) > max_meters {
            continue;
        }
        if let Some(destination) = destination_at(connection, scored, end).await? {
            return Ok(Some((destination, is_reversed)));
        }
    }
    Ok(None)
}

fn unbroken_ends(scored: &ScoredRun<'_>) -> Option<(LatLng, LatLng)> {
    let stretches = &scored.track.counted_stretches;
    let is_unbroken = stretches.windows(2).all(|pair| {
        pair[0]
            .last()
            .zip(pair[1].first())
            .is_some_and(|(end, start)| {
                end.position.distance_m(start.position) <= MAX_ROUTE_GAP_METERS
            })
    });
    let first = stretches.first()?.first()?.position;
    let last = stretches.last()?.last()?.position;
    is_unbroken.then_some((first, last))
}

async fn destination_at(
    connection: &mut PgConnection,
    scored: &ScoredRun<'_>,
    position: LatLng,
) -> Result<Option<Destination>, ApiError> {
    let max_meters = scored.rules.trade.end_distance_meters;
    let base =
        bases::nearest_rival_base(connection, scored.player_id, position, max_meters).await?;
    if let Some((player_id, _)) = base {
        return Ok(Some(Destination::Player(player_id)));
    }
    let point = strategic_points::nearest_point(connection, position, max_meters).await?;
    Ok(point.map(|point| Destination::Point(point.id)))
}

async fn known_trade_hexes_along(
    connection: &mut PgConnection,
    path: &[CellIndex],
) -> Result<HashSet<CellIndex>, ApiError> {
    let near: HashSet<CellIndex> = path
        .iter()
        .flat_map(|hex| hex.grid_disk::<Vec<_>>(1))
        .collect();
    let numbers: Vec<i64> = near
        .into_iter()
        .map(hex_to_number)
        .collect::<Result<_, _>>()?;
    let known: Vec<i64> = sqlx::query_scalar(TRADE_HEXES)
        .bind(numbers)
        .fetch_all(connection)
        .await?;
    known.into_iter().map(hex_from_number).collect()
}

async fn find_or_build(
    connection: &mut PgConnection,
    scored: &ScoredRun<'_>,
    destination: Destination,
    path: &[CellIndex],
) -> Result<Option<(Uuid, Vec<CellIndex>)>, ApiError> {
    let routes: Vec<RouteRow> = sqlx::query_as(ROUTES_OF_PLAYER)
        .bind(scored.player_id)
        .fetch_all(&mut *connection)
        .await?;
    for route in routes.iter().filter(|route| route.leads_to(destination)) {
        let hexes = route.cells()?;
        if is_same_route(&hexes, path) {
            return Ok(Some((route.id, hexes)));
        }
    }
    let max_routes = usize::try_from(scored.rules.trade.max_routes).unwrap_or(0);
    if routes.len() >= max_routes || path.is_empty() {
        return Ok(None);
    }
    let (player_id, point_id) = match destination {
        Destination::Player(id) => (Some(id), None),
        Destination::Point(id) => (None, Some(id)),
    };
    let numbers: Vec<i64> = path
        .iter()
        .map(|hex| hex_to_number(*hex))
        .collect::<Result<_, _>>()?;
    let id = sqlx::query_scalar(INSERT_ROUTE)
        .bind(scored.player_id)
        .bind(player_id)
        .bind(point_id)
        .bind(numbers)
        .bind(scored.track.counted_distance_meters)
        .fetch_one(connection)
        .await?;
    Ok(Some((id, path.to_vec())))
}

async fn strengthen(
    connection: &mut PgConnection,
    scored: &ScoredRun<'_>,
    hexes: HashSet<CellIndex>,
) -> Result<i32, ApiError> {
    let rules = &scored.rules.trade;
    let numbers: Vec<i64> = hexes
        .into_iter()
        .map(hex_to_number)
        .collect::<Result<_, _>>()?;
    let added = (rules.capacity_per_run * i64::from(scored.power_percent) / PERCENT).max(1);
    let strengthened = sqlx::query(STRENGTHEN)
        .bind(numbers)
        .bind(scored.player_id)
        .bind(scored.finished_at_ms)
        .bind(scored.rules.hexes.same_hex_pause_hours * MS_PER_HOUR)
        .bind(added)
        .bind(rules.max_capacity)
        .bind(scored.finished_at_ms + rules.fade_days * MS_PER_DAY)
        .execute(connection)
        .await?;
    i32::try_from(strengthened.rows_affected()).map_err(ApiError::unavailable)
}
