use crate::{
    features::{players::Zone, scoring::ScoredRun},
    shared::{
        api_error::ApiError,
        positions::{box_around, from_point},
    },
};
use codename_run_api_contract::PlayerId;
use codename_run_game_rules::{Capture, Holding, MS_PER_HOUR};
use h3o::LatLng;
use sqlx::{
    FromRow, PgConnection,
    postgres::types::{PgBox, PgPoint},
};
use uuid::Uuid;

const POINTS_IN_BOX: &str = "
    SELECT point.id, point.position, point.owner_id, point.strength_percent,
        coalesce(visit.progress_percent, 0) AS progress_percent,
        (extract(epoch FROM visit.visited_at) * 1000)::bigint AS visited_at_ms
    FROM strategic_points point
    LEFT JOIN point_visits visit ON visit.point_id = point.id AND visit.player_id = $1
    WHERE point.position <@ $2
";
const SAVE_POINT: &str =
    "UPDATE strategic_points SET owner_id = $2, strength_percent = $3 WHERE id = $1";
const SAVE_VISIT: &str = "
    INSERT INTO point_visits (point_id, player_id, progress_percent, visited_at)
    VALUES ($1, $2, $3, to_timestamp($4 / 1000.0))
    ON CONFLICT (point_id, player_id) DO UPDATE
    SET progress_percent = excluded.progress_percent,
        visited_at = greatest(point_visits.visited_at, excluded.visited_at)
";

#[derive(FromRow)]
struct PointRow {
    id: Uuid,
    position: PgPoint,
    owner_id: Option<PlayerId>,
    strength_percent: i32,
    progress_percent: i32,
    visited_at_ms: Option<i64>,
}

pub struct PointNear {
    pub id: Uuid,
    pub meters: f64,
}

pub async fn nearest_point(
    connection: &mut PgConnection,
    position: LatLng,
    max_meters: f64,
) -> Result<Option<PointNear>, ApiError> {
    let nobody = PlayerId::nil();
    let rows = points_in(connection, nobody, box_around(position, max_meters)).await?;
    let mut nearest: Option<PointNear> = None;
    for row in rows {
        let meters = from_point(&row.position)?.distance_m(position);
        let is_nearer = nearest.as_ref().is_none_or(|known| meters < known.meters);
        if meters <= max_meters && is_nearer {
            nearest = Some(PointNear { id: row.id, meters });
        }
    }
    Ok(nearest)
}

pub async fn visit_points(
    connection: &mut PgConnection,
    scored: &ScoredRun<'_>,
    zone: Option<&Zone>,
) -> Result<i32, ApiError> {
    let rules = &scored.rules.points;
    let Some(area) = area_of(scored, rules.reach_meters).filter(|_| rules.is_on) else {
        return Ok(0);
    };
    let mut visited = 0;
    for point in points_in(connection, scored.player_id, area).await? {
        let position = from_point(&point.position)?;
        let is_hidden = zone.is_some_and(|zone| zone.contains(position));
        if is_hidden || !is_reached(scored, position) || !is_rested(scored, &point) {
            continue;
        }
        save(connection, scored, &point).await?;
        visited += 1;
    }
    Ok(visited)
}

async fn points_in(
    connection: &mut PgConnection,
    player_id: PlayerId,
    area: PgBox,
) -> Result<Vec<PointRow>, ApiError> {
    Ok(sqlx::query_as(POINTS_IN_BOX)
        .bind(player_id)
        .bind(area)
        .fetch_all(connection)
        .await?)
}

fn area_of(scored: &ScoredRun<'_>, reach_meters: f64) -> Option<PgBox> {
    scored
        .track
        .counted_stretches
        .iter()
        .flatten()
        .map(|fix| box_around(fix.position, reach_meters))
        .reduce(|all, one| PgBox {
            upper_right_x: all.upper_right_x.max(one.upper_right_x),
            upper_right_y: all.upper_right_y.max(one.upper_right_y),
            lower_left_x: all.lower_left_x.min(one.lower_left_x),
            lower_left_y: all.lower_left_y.min(one.lower_left_y),
        })
}

fn is_reached(scored: &ScoredRun<'_>, position: LatLng) -> bool {
    scored
        .track
        .counted_stretches
        .iter()
        .flatten()
        .any(|fix| fix.position.distance_m(position) <= scored.rules.points.reach_meters)
}

fn is_rested(scored: &ScoredRun<'_>, point: &PointRow) -> bool {
    let pause_ms = scored.rules.points.pause_hours * MS_PER_HOUR;
    point
        .visited_at_ms
        .is_none_or(|visited_at_ms| (scored.finished_at_ms - visited_at_ms).abs() >= pause_ms)
}

async fn save(
    connection: &mut PgConnection,
    scored: &ScoredRun<'_>,
    point: &PointRow,
) -> Result<(), ApiError> {
    let strength_percent = point.strength_percent;
    let holding = match point.owner_id {
        Some(owner_id) if owner_id == scored.player_id => Holding::Mine { strength_percent },
        Some(_) => Holding::Rival { strength_percent },
        None => Holding::Unowned {
            progress_percent: point.progress_percent,
        },
    };
    let (owner_id, strength, progress) =
        match holding.pass(scored.power_percent, scored.rules.points.max_level) {
            Capture::Started { progress_percent } => (None, 0, progress_percent),
            Capture::Weakened { strength_percent } => (point.owner_id, strength_percent, 0),
            Capture::Claimed { strength_percent }
            | Capture::Strengthened { strength_percent }
            | Capture::Kept { strength_percent }
            | Capture::Taken { strength_percent } => (Some(scored.player_id), strength_percent, 0),
        };
    sqlx::query(SAVE_POINT)
        .bind(point.id)
        .bind(owner_id)
        .bind(strength)
        .execute(&mut *connection)
        .await?;
    sqlx::query(SAVE_VISIT)
        .bind(point.id)
        .bind(scored.player_id)
        .bind(progress)
        .bind(scored.finished_at_ms)
        .execute(connection)
        .await?;
    Ok(())
}
