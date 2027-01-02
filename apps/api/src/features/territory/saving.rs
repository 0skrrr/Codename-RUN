use crate::{
    features::scoring::ScoredRun,
    shared::{
        api_error::ApiError,
        positions::{center_of, hex_to_number, to_point},
    },
};
use codename_run_api_contract::PlayerId;
use h3o::{CellIndex, Resolution};
use sqlx::{PgConnection, postgres::types::PgPoint};

const SAVE_HEXES: &str = "
    WITH change AS (
        INSERT INTO hex_changes
            (player_id, run_id, hex, previous_owner_id, previous_strength_percent)
        SELECT $1, $2, * FROM unnest($3::bigint[], $4::uuid[], $5::integer[])
        RETURNING id, hex
    )
    INSERT INTO hexes
        (hex, owner_id, strength_percent, fades_at, center, parent_9, parent_7, change_id)
    SELECT new.hex, new.owner_id, new.strength_percent, to_timestamp(new.fades_at_ms / 1000.0),
        new.center, new.parent_9, new.parent_7, change.id
    FROM unnest($3::bigint[], $6::uuid[], $7::integer[], $8::bigint[],
            $9::point[], $10::bigint[], $11::bigint[])
        AS new (hex, owner_id, strength_percent, fades_at_ms, center, parent_9, parent_7)
    JOIN change ON change.hex = new.hex
    ON CONFLICT (hex) DO UPDATE
    SET owner_id = excluded.owner_id, strength_percent = excluded.strength_percent,
        fades_at = excluded.fades_at, change_id = excluded.change_id
";
const SAVE_VISITS: &str = "
    INSERT INTO hex_visits (hex, player_id, progress_percent, visited_at)
    SELECT visit.hex, $1, visit.progress_percent, to_timestamp($2 / 1000.0)
    FROM unnest($3::bigint[], $4::integer[]) AS visit (hex, progress_percent)
    ON CONFLICT (hex, player_id) DO UPDATE
    SET progress_percent = excluded.progress_percent,
        visited_at = greatest(hex_visits.visited_at, excluded.visited_at)
";

pub struct HexChange {
    pub hex: CellIndex,
    pub number: i64,
    pub previous: Option<(PlayerId, i32)>,
    pub owner_id: PlayerId,
    pub strength_percent: i32,
    pub fades_at_ms: i64,
}

#[derive(Default)]
pub struct Changes {
    hexes: Vec<i64>,
    previous_owners: Vec<Option<PlayerId>>,
    previous_strengths: Vec<Option<i32>>,
    owners: Vec<PlayerId>,
    strengths: Vec<i32>,
    fades_at_ms: Vec<i64>,
    centers: Vec<PgPoint>,
    parents_9: Vec<i64>,
    parents_7: Vec<i64>,
    visited: Vec<i64>,
    progress: Vec<i32>,
}

impl Changes {
    pub fn visit(&mut self, hex: i64, progress_percent: i32) {
        self.visited.push(hex);
        self.progress.push(progress_percent);
    }

    pub fn hold(&mut self, change: HexChange) -> Result<(), ApiError> {
        self.parents_9.push(parent(change.hex, Resolution::Nine)?);
        self.parents_7.push(parent(change.hex, Resolution::Seven)?);
        self.centers.push(to_point(center_of(change.hex)));
        self.hexes.push(change.number);
        self.previous_owners
            .push(change.previous.map(|(owner_id, _)| owner_id));
        self.previous_strengths
            .push(change.previous.map(|(_, strength)| strength));
        self.owners.push(change.owner_id);
        self.strengths.push(change.strength_percent);
        self.fades_at_ms.push(change.fades_at_ms);
        Ok(())
    }

    pub async fn save(
        self,
        connection: &mut PgConnection,
        scored: &ScoredRun<'_>,
    ) -> Result<(), ApiError> {
        sqlx::query(SAVE_HEXES)
            .bind(scored.player_id)
            .bind(scored.run_id)
            .bind(&self.hexes)
            .bind(&self.previous_owners)
            .bind(&self.previous_strengths)
            .bind(&self.owners)
            .bind(&self.strengths)
            .bind(&self.fades_at_ms)
            .bind(&self.centers)
            .bind(&self.parents_9)
            .bind(&self.parents_7)
            .execute(&mut *connection)
            .await?;
        sqlx::query(SAVE_VISITS)
            .bind(scored.player_id)
            .bind(scored.finished_at_ms)
            .bind(&self.visited)
            .bind(&self.progress)
            .execute(connection)
            .await?;
        Ok(())
    }
}

fn parent(hex: CellIndex, resolution: Resolution) -> Result<i64, ApiError> {
    hex.parent(resolution)
        .ok_or_else(|| ApiError::unavailable("a hex has no parent"))
        .and_then(hex_to_number)
}
