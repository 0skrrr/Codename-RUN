use super::saving::{Changes, HexChange};
use crate::{
    features::{players::Zone, scoring::ScoredRun},
    shared::{
        api_error::ApiError,
        positions::{center_of, hex_to_number},
    },
};
use codename_run_api_contract::PlayerId;
use codename_run_game_rules::{Capture, GameRules, Holding, MS_PER_DAY, MS_PER_HOUR};
use h3o::CellIndex;
use sqlx::{FromRow, PgConnection};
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
        changes.hold(HexChange {
            hex,
            number,
            previous: held.map(|held| (held.owner_id, held.strength_percent)),
            owner_id,
            strength_percent: strength,
            fades_at_ms,
        })?;
        Ok(())
    }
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
