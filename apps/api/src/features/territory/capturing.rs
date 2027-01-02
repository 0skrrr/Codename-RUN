use crate::{
    features::{players::Zone, scoring::ScoredRun},
    shared::{
        api_error::ApiError,
        positions::{center_of, hex_to_number, to_point},
    },
};
use codename_run_api_contract::PlayerId;
use codename_run_game_rules::{Capture, GameRules, Holding, MS_PER_DAY, MS_PER_HOUR};
use h3o::{CellIndex, Resolution};
use sqlx::{FromRow, PgConnection, postgres::types::PgPoint};
use std::collections::HashMap;

const INSIDE_CANDIDATES_PER_HEX: usize = 20;

const READ_HEXES: &str = "
    SELECT hexes.hex, hexes.owner_id, hexes.strength_percent,
        (extract(epoch FROM hexes.fades_at) * 1000)::bigint AS fades_at_ms,
        bases.hex IS NOT NULL AS is_base
    FROM hexes LEFT JOIN bases ON bases.hex = hexes.hex
    WHERE hexes.hex = ANY($1)
";
const READ_VISITS: &str = "
    SELECT hex, progress_percent, (extract(epoch FROM visited_at) * 1000)::bigint AS visited_at_ms
    FROM hex_visits WHERE player_id = $1 AND hex = ANY($2)
";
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

#[derive(Debug, Default, Clone, Copy)]
pub struct HexCounts {
    pub claimed: i32,
    pub inside_loops: i32,
    pub taken: i32,
    pub strengthened: i32,
    pub weakened: i32,
    pub started: i32,
}

#[derive(FromRow)]
struct HexRow {
    hex: i64,
    owner_id: PlayerId,
    strength_percent: i32,
    fades_at_ms: i64,
    is_base: bool,
}

#[derive(FromRow)]
struct VisitRow {
    hex: i64,
    progress_percent: i32,
    visited_at_ms: i64,
}

struct Situation<'a> {
    player_id: PlayerId,
    visited_at_ms: i64,
    power_percent: i32,
    rules: &'a GameRules,
    hexes: HashMap<i64, HexRow>,
    visits: HashMap<i64, VisitRow>,
}

#[derive(Default)]
struct Changes {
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

pub async fn capture(
    connection: &mut PgConnection,
    scored: &ScoredRun<'_>,
    zone: Option<&Zone>,
) -> Result<HexCounts, ApiError> {
    let is_public = |hex: &&CellIndex| zone.is_none_or(|zone| !zone.contains(center_of(**hex)));
    let max_inside = scored.rules.loops.max_hexes;
    let path: Vec<CellIndex> = scored.path.iter().filter(is_public).copied().collect();
    let inside: Vec<CellIndex> = scored
        .inside
        .iter()
        .filter(is_public)
        .take(max_inside * INSIDE_CANDIDATES_PER_HEX)
        .copied()
        .collect();
    let situation = Situation::read(connection, scored, path.iter().chain(&inside)).await?;
    let mut changes = Changes::default();
    let mut counts = HexCounts::default();
    for hex in path {
        situation.pass(hex, &mut changes, &mut counts)?;
    }
    let mut filled = 0;
    for hex in inside {
        if filled == max_inside {
            break;
        }
        filled += usize::from(situation.fill(hex, &mut changes, &mut counts)?);
    }
    changes.save(connection, scored).await?;
    Ok(counts)
}

impl<'a> Situation<'a> {
    async fn read(
        connection: &mut PgConnection,
        scored: &ScoredRun<'a>,
        hexes: impl Iterator<Item = &CellIndex>,
    ) -> Result<Self, ApiError> {
        let numbers: Vec<i64> = hexes
            .map(|hex| hex_to_number(*hex))
            .collect::<Result<_, _>>()?;
        let hexes: Vec<HexRow> = sqlx::query_as(READ_HEXES)
            .bind(&numbers)
            .fetch_all(&mut *connection)
            .await?;
        let visits: Vec<VisitRow> = sqlx::query_as(READ_VISITS)
            .bind(scored.player_id)
            .bind(&numbers)
            .fetch_all(connection)
            .await?;
        Ok(Self {
            player_id: scored.player_id,
            visited_at_ms: scored.finished_at_ms,
            power_percent: scored.power_percent,
            rules: scored.rules,
            hexes: hexes.into_iter().map(|row| (row.hex, row)).collect(),
            visits: visits.into_iter().map(|row| (row.hex, row)).collect(),
        })
    }

    fn can_change(&self, hex: i64) -> bool {
        let pause_ms = self.rules.hexes.same_hex_pause_hours * MS_PER_HOUR;
        let is_rested = self
            .visits
            .get(&hex)
            .is_none_or(|visit| (self.visited_at_ms - visit.visited_at_ms).abs() >= pause_ms);
        let is_others_base = self
            .hexes
            .get(&hex)
            .is_some_and(|held| held.is_base && held.owner_id != self.player_id);
        is_rested && !is_others_base
    }

    fn holding(&self, hex: i64) -> Holding {
        match self.hexes.get(&hex) {
            Some(held) if held.owner_id == self.player_id => Holding::Mine {
                strength_percent: held.strength_percent,
            },
            Some(held) => Holding::Rival {
                strength_percent: held.strength_percent,
            },
            None => Holding::Unowned {
                progress_percent: self
                    .visits
                    .get(&hex)
                    .map_or(0, |visit| visit.progress_percent),
            },
        }
    }

    fn capture_at(&self, hex: i64) -> Option<Capture> {
        self.can_change(hex).then(|| {
            self.holding(hex)
                .pass(self.power_percent, self.rules.hexes.max_strength)
        })
    }

    fn pass(
        &self,
        hex: CellIndex,
        changes: &mut Changes,
        counts: &mut HexCounts,
    ) -> Result<(), ApiError> {
        let number = hex_to_number(hex)?;
        let Some(capture) = self.capture_at(number) else {
            return Ok(());
        };
        counts.add(capture);
        self.record(hex, number, capture, changes)
    }

    fn fill(
        &self,
        hex: CellIndex,
        changes: &mut Changes,
        counts: &mut HexCounts,
    ) -> Result<bool, ApiError> {
        let number = hex_to_number(hex)?;
        if self.hexes.contains_key(&number) {
            return Ok(false);
        }
        let Some(capture) = self.capture_at(number) else {
            return Ok(false);
        };
        match capture {
            Capture::Claimed { .. } => counts.inside_loops += 1,
            other => counts.add(other),
        }
        self.record(hex, number, capture, changes)?;
        Ok(true)
    }

    fn record(
        &self,
        hex: CellIndex,
        number: i64,
        capture: Capture,
        changes: &mut Changes,
    ) -> Result<(), ApiError> {
        let held = self.hexes.get(&number);
        let fresh_ms = self.visited_at_ms + self.rules.fading.days * MS_PER_DAY;
        let (owner_id, strength, fades_at_ms, progress) = match (capture, held) {
            (Capture::Started { progress_percent }, _) => {
                changes.visit(number, progress_percent);
                return Ok(());
            }
            (Capture::Weakened { strength_percent }, Some(held)) => {
                (held.owner_id, strength_percent, held.fades_at_ms, 0)
            }
            (
                Capture::Strengthened { strength_percent } | Capture::Kept { strength_percent },
                Some(held),
            ) => {
                let fades_at_ms = held.fades_at_ms.max(fresh_ms);
                (self.player_id, strength_percent, fades_at_ms, 0)
            }
            (
                Capture::Claimed { strength_percent }
                | Capture::Taken { strength_percent }
                | Capture::Weakened { strength_percent }
                | Capture::Strengthened { strength_percent }
                | Capture::Kept { strength_percent },
                _,
            ) => (self.player_id, strength_percent, fresh_ms, 0),
        };
        changes.visit(number, progress);
        changes.hexes.push(number);
        changes.previous_owners.push(held.map(|held| held.owner_id));
        changes
            .previous_strengths
            .push(held.map(|held| held.strength_percent));
        changes.owners.push(owner_id);
        changes.strengths.push(strength);
        changes.fades_at_ms.push(fades_at_ms);
        changes.centers.push(to_point(center_of(hex)));
        changes.parents_9.push(parent(hex, Resolution::Nine)?);
        changes.parents_7.push(parent(hex, Resolution::Seven)?);
        Ok(())
    }
}

fn parent(hex: CellIndex, resolution: Resolution) -> Result<i64, ApiError> {
    hex.parent(resolution)
        .ok_or_else(|| ApiError::unavailable("a hex has no parent"))
        .and_then(hex_to_number)
}

impl HexCounts {
    fn add(&mut self, capture: Capture) {
        let count = match capture {
            Capture::Started { .. } => &mut self.started,
            Capture::Claimed { .. } => &mut self.claimed,
            Capture::Strengthened { .. } => &mut self.strengthened,
            Capture::Weakened { .. } => &mut self.weakened,
            Capture::Taken { .. } => &mut self.taken,
            Capture::Kept { .. } => return,
        };
        *count += 1;
    }
}

impl Changes {
    fn visit(&mut self, hex: i64, progress_percent: i32) {
        self.visited.push(hex);
        self.progress.push(progress_percent);
    }

    async fn save(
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
