use crate::{
    features::{
        players::{Player, Today, UploadedRun},
        scenarios::Scenario,
        world::HeldRunKey,
    },
    shared::random::Dice,
};
use codename_run_api_contract::{PlayerId, ReviewDecision, RunId};
use std::collections::HashMap;

pub struct Reviewers {
    dice: Dice,
    rejections: HashMap<PlayerId, u32>,
}

impl Reviewers {
    pub fn new(scenario: &Scenario) -> Self {
        Self {
            dice: Dice::new(scenario.seed, "admins"),
            rejections: HashMap::new(),
        }
    }

    pub async fn review(&mut self, today: Today<'_>, players: &[Player], runs: &[UploadedRun]) {
        let team = &today.scenario.admins;
        let truth: HashMap<HeldRunKey, bool> = runs
            .iter()
            .map(|run| ((players[run.player].id, run.run_id), run.cheat.is_some()))
            .collect();
        let mut left = team.reviews_per_day;
        while left > 0 {
            let Ok(held) = today.world.admin.held_runs().await else {
                return;
            };
            if held.runs.is_empty() {
                return;
            }
            for run in held.runs.iter().take(left) {
                left -= 1;
                let key: (PlayerId, RunId) = (run.player_id, run.run_id);
                let is_cheated = truth.get(&key).copied().unwrap_or(false);
                let is_mistaken = self.dice.is_lucky(team.mistake_percent);
                self.decide(today, key, is_cheated != is_mistaken).await;
            }
        }
    }

    async fn decide(&mut self, today: Today<'_>, run: HeldRunKey, is_rejected: bool) {
        let admin = &today.world.admin;
        let decision = if is_rejected {
            ReviewDecision::Reject
        } else {
            ReviewDecision::Approve
        };
        if admin.decide(run, decision).await.is_err() || !is_rejected {
            return;
        }
        let rejections = self.rejections.entry(run.0).or_insert(0);
        *rejections += 1;
        if Some(*rejections) == today.scenario.admins.suspends_after_rejections {
            let _ = admin.suspend(run.0).await;
        }
    }
}
