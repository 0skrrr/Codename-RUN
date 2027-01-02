use super::{findings::CheatFinding, variant::VariantResult};
use crate::features::scenarios::{Cheat, Goals};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalResult {
    pub goal: &'static str,
    pub cheat: Option<Cheat>,
    pub is_limit: bool,
    pub wanted: f64,
    pub reached: f64,
    pub is_met: bool,
}

pub fn percent(part: usize, whole: usize) -> f64 {
    part as f64 / whole.max(1) as f64 * 100.0
}

fn goal(
    goal: &'static str,
    cheat: Option<Cheat>,
    is_limit: bool,
    wanted: Option<f64>,
    reached: f64,
) -> Option<GoalResult> {
    let wanted = wanted?;
    Some(GoalResult {
        goal,
        cheat,
        is_limit,
        wanted,
        reached,
        is_met: if is_limit {
            reached <= wanted
        } else {
            reached >= wanted
        },
    })
}

fn caught_percent<'a>(cheats: impl Iterator<Item = &'a CheatFinding> + Clone) -> f64 {
    let runs = cheats.clone().map(|finding| finding.runs).sum();
    percent(
        cheats
            .map(|finding| finding.rejected + finding.held + finding.counted_as_ride)
            .sum(),
        runs,
    )
}

pub fn check_goals(goals: &Goals, result: &VariantResult) -> Vec<GoalResult> {
    let honest_runs = result.honest.iter().map(|finding| finding.runs).sum();
    let suspected = result
        .honest
        .iter()
        .map(|finding| finding.held + finding.wrongly_rejected)
        .sum();
    let last = result.days.last();
    let landowners = last.map_or(0, |day| day.landowners);
    let problems = goals.max_problems.map(|limit| limit as f64);
    let caught_overall = result
        .cheats
        .iter()
        .filter(|finding| finding.cheat != Cheat::ImitatesRunner);
    let overall = [
        goal(
            "problems",
            None,
            true,
            problems,
            result.problem_count as f64,
        ),
        goal(
            "honestSuspected",
            None,
            true,
            goals.max_honest_suspected_percent,
            percent(suspected, honest_runs),
        ),
        goal(
            "cheatsCaught",
            None,
            false,
            goals.min_cheats_caught_percent,
            caught_percent(caught_overall),
        ),
        goal(
            "slowestAnswers",
            None,
            true,
            goals.max_slowest_five_percent_ms,
            result.slowest_five_percent_ms,
        ),
        goal(
            "playersWithLand",
            None,
            false,
            goals.min_players_with_land_percent,
            percent(landowners, result.players.len()),
        ),
        goal(
            "landOfTopPlayer",
            None,
            true,
            goals.max_land_of_top_player_percent,
            last.map_or(0.0, |day| day.top_player_percent),
        ),
    ];
    let by_cheat = goals
        .min_caught_percent_by_cheat
        .iter()
        .filter_map(|(cheat, wanted)| {
            let finding = result
                .cheats
                .iter()
                .filter(|finding| finding.cheat == *cheat);
            finding.clone().next()?;
            goal(
                "cheatCaught",
                Some(*cheat),
                false,
                Some(*wanted),
                caught_percent(finding),
            )
        });
    overall.into_iter().flatten().chain(by_cheat).collect()
}
