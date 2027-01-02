use super::evening::Snapshot;
use crate::features::{
    players::{Player, UploadedRun},
    scenarios::Cheat,
    world::World,
};
use codename_run_api_contract::{
    Activity, PlayerId, RunId, RunReason, RunResult, RunStatus, Signal, SignalCode,
};
use serde::Serialize;
use sqlx::{FromRow, types::Json};
use std::{
    collections::{BTreeMap, HashMap},
    error::Error,
};

const FINAL_RESULTS: &str = "
    SELECT player_id, run_id, status, signals, suspicion_points,
        coalesce(average_kmh >= (rules->'antiCheat'->>'doubtfulRunKmh')::double precision, false)
            AS is_fast
    FROM run_results
";
const COUNTED: &str = "counted";

#[derive(FromRow)]
struct FinalResult {
    player_id: PlayerId,
    run_id: RunId,
    status: String,
    signals: Json<Vec<Signal>>,
    suspicion_points: i64,
    is_fast: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalCount {
    pub signal: SignalCode,
    pub runs: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheatFinding {
    pub cheat: Cheat,
    pub runs: usize,
    pub rejected: usize,
    pub held: usize,
    pub counted: usize,
    pub counted_as_ride: usize,
    pub counted_after_review: usize,
    pub claimed_hexes: i64,
    pub signals: Vec<SignalCount>,
    pub reasons: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HonestFinding {
    pub persona: String,
    pub runs: usize,
    pub counted: usize,
    pub counted_as_ride: usize,
    pub held: usize,
    pub wrongly_rejected: usize,
    pub ordinary_rejections: usize,
    pub highest_suspicion: i64,
    pub signals: Vec<SignalCount>,
    pub reasons: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerFinding {
    pub number: usize,
    pub persona: String,
    pub cheats: Vec<Cheat>,
    pub activity: Activity,
    pub runs: usize,
    pub kilometers: f64,
    pub gained_hexes: i64,
    pub hexes: usize,
}

pub struct Outcome {
    pub players: Vec<PlayerFinding>,
    pub cheats: Vec<CheatFinding>,
    pub honest: Vec<HonestFinding>,
}

type Results = HashMap<(PlayerId, RunId), FinalResult>;

pub async fn read(
    world: &World,
    players: &[Player],
    runs: &[UploadedRun],
    snapshots: &[Snapshot],
) -> Result<Outcome, Box<dyn Error>> {
    let rows: Vec<FinalResult> = sqlx::query_as(FINAL_RESULTS)
        .fetch_all(world.database.pool())
        .await?;
    let results: Results = rows
        .into_iter()
        .map(|row| ((row.player_id, row.run_id), row))
        .collect();
    let mut by_cheat: BTreeMap<Cheat, Vec<&UploadedRun>> = BTreeMap::new();
    let mut by_persona: BTreeMap<&str, Vec<&UploadedRun>> = BTreeMap::new();
    for run in runs {
        match run.cheat {
            Some(cheat) => by_cheat.entry(cheat).or_default().push(run),
            None => by_persona
                .entry(&players[run.player].persona_name)
                .or_default()
                .push(run),
        }
    }
    Ok(Outcome {
        players: players
            .iter()
            .map(|player| player_finding(player, runs, snapshots.last()))
            .collect(),
        cheats: by_cheat
            .into_iter()
            .map(|(cheat, runs)| cheat_finding(cheat, &runs, players, &results))
            .collect(),
        honest: by_persona
            .into_iter()
            .map(|(persona, runs)| honest_finding(persona, &runs, players, &results))
            .collect(),
    })
}

fn gained_hexes(result: &RunResult) -> i64 {
    i64::from(result.claimed_hexes) + i64::from(result.loop_hexes) + i64::from(result.taken_hexes)
}

fn player_finding(player: &Player, runs: &[UploadedRun], last: Option<&Snapshot>) -> PlayerFinding {
    let own: Vec<&UploadedRun> = runs
        .iter()
        .filter(|run| run.player == player.index)
        .collect();
    PlayerFinding {
        number: player.index + 1,
        persona: player.persona_name.clone(),
        cheats: player.persona.cheats.clone(),
        activity: player.persona.activity,
        runs: own.len(),
        kilometers: own
            .iter()
            .map(|run| run.first_result.counted_distance_meters / 1000.0)
            .sum(),
        gained_hexes: own.iter().map(|run| gained_hexes(&run.first_result)).sum(),
        hexes: last.map_or(0, |snapshot| {
            let is_own = |hex: &&(String, usize, i32)| hex.1 == player.index;
            snapshot.0.iter().filter(is_own).count()
        }),
    }
}

fn count_status(runs: &[&UploadedRun], status: RunStatus) -> usize {
    runs.iter()
        .filter(|run| run.first_result.status == status)
        .count()
}

fn counted_as_ride(runs: &[&UploadedRun], players: &[Player], results: &Results) -> usize {
    runs.iter()
        .filter(|run| run.activity == Activity::Run)
        .filter(|run| run.first_result.status == RunStatus::Counted)
        .filter(|run| {
            let result = results.get(&(players[run.player].id, run.run_id));
            result.is_some_and(|result| {
                let lacks_steps = |signal: &Signal| signal.code == SignalCode::MissingSteps;
                let is_unproven = !run.has_steps && result.is_fast;
                is_unproven || result.signals.0.iter().any(lacks_steps)
            })
        })
        .count()
}

fn final_results<'a>(
    runs: &[&UploadedRun],
    players: &[Player],
    results: &'a Results,
) -> Vec<&'a FinalResult> {
    runs.iter()
        .filter_map(|run| results.get(&(players[run.player].id, run.run_id)))
        .collect()
}

fn signal_counts(results: &[&FinalResult]) -> Vec<SignalCount> {
    let mut counts: Vec<SignalCount> = Vec::new();
    for signal in results.iter().flat_map(|result| &result.signals.0) {
        match counts.iter_mut().find(|known| known.signal == signal.code) {
            Some(known) => known.runs += 1,
            None => counts.push(SignalCount {
                signal: signal.code,
                runs: 1,
            }),
        }
    }
    counts.sort_by_key(|count| std::cmp::Reverse(count.runs));
    counts
}

fn reasons(runs: &[&UploadedRun]) -> BTreeMap<String, usize> {
    let mut reasons = BTreeMap::new();
    for reason in runs.iter().filter_map(|run| run.first_result.reason) {
        let name = serde_json::to_value(reason)
            .ok()
            .and_then(|name| name.as_str().map(str::to_owned));
        *reasons.entry(name.unwrap_or_default()).or_insert(0) += 1;
    }
    reasons
}

fn cheat_finding(
    cheat: Cheat,
    runs: &[&UploadedRun],
    players: &[Player],
    results: &Results,
) -> CheatFinding {
    let finals = final_results(runs, players, results);
    CheatFinding {
        cheat,
        runs: runs.len(),
        rejected: count_status(runs, RunStatus::Rejected),
        held: count_status(runs, RunStatus::Held),
        counted: count_status(runs, RunStatus::Counted),
        counted_as_ride: counted_as_ride(runs, players, results),
        counted_after_review: finals
            .iter()
            .filter(|result| result.status == COUNTED)
            .count(),
        claimed_hexes: runs.iter().map(|run| gained_hexes(&run.first_result)).sum(),
        signals: signal_counts(&finals),
        reasons: reasons(runs),
    }
}

fn is_wrong_for_honest(reason: Option<RunReason>) -> bool {
    !matches!(
        reason,
        Some(
            RunReason::TooShort
                | RunReason::NoTradeRoute
                | RunReason::NoUsablePoints
                | RunReason::AccountRequired
                | RunReason::ActivityNotAllowed
        )
    )
}

fn honest_finding(
    persona: &str,
    runs: &[&UploadedRun],
    players: &[Player],
    results: &Results,
) -> HonestFinding {
    let finals = final_results(runs, players, results);
    let rejected = count_status(runs, RunStatus::Rejected);
    let wrongly_rejected = runs
        .iter()
        .filter(|run| run.first_result.status == RunStatus::Rejected)
        .filter(|run| is_wrong_for_honest(run.first_result.reason))
        .count();
    HonestFinding {
        persona: persona.to_owned(),
        runs: runs.len(),
        counted: count_status(runs, RunStatus::Counted),
        counted_as_ride: counted_as_ride(runs, players, results),
        held: count_status(runs, RunStatus::Held),
        wrongly_rejected,
        ordinary_rejections: rejected - wrongly_rejected,
        highest_suspicion: finals
            .iter()
            .map(|result| result.suspicion_points)
            .max()
            .unwrap_or(0),
        signals: signal_counts(&finals),
        reasons: reasons(runs),
    }
}
