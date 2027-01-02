use super::{
    admins::Reviewers,
    checks::check_evening,
    evening::{DaySummary, Observer, Snapshot},
    findings::{self, CheatFinding, HonestFinding, PlayerFinding},
    goals::{GoalResult, check_goals},
    people::create_players,
};
use crate::{
    features::{
        players::{
            KnownRun, Player, Today, Upload, UploadedRun, cause_mischief, join, record_day,
            run_errands, upload,
        },
        recordings::moved_in_time,
        scenarios::{Cheat, Scenario, Variant},
        streets::Town,
        world::{Problem, Speed, World},
    },
    shared::{
        geo::{METERS_PER_KM, MS_PER_DAY},
        random::Dice,
    },
};
use codename_run_api_contract::StrategicPointChange;
use futures_util::{StreamExt, stream};
use serde::Serialize;
use serde_json::Value;
use std::{collections::BTreeMap, error::Error, sync::Arc, time::Instant};

pub struct Options {
    pub database_url: String,
    pub keeps_database: bool,
    pub is_quiet: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantResult {
    pub name: String,
    pub settings: BTreeMap<String, Value>,
    pub seconds: f64,
    pub days: Vec<DaySummary>,
    #[serde(skip)]
    pub snapshots: Vec<Snapshot>,
    pub players: Vec<PlayerFinding>,
    pub cheats: Vec<CheatFinding>,
    pub honest: Vec<HonestFinding>,
    pub speeds: Vec<Speed>,
    pub slowest_five_percent_ms: f64,
    pub problem_count: usize,
    pub problems: Vec<Problem>,
    pub goals: Vec<GoalResult>,
}

pub async fn play_variant(
    scenario: &Scenario,
    variant: &Variant,
    town: &Town,
    options: &Options,
) -> Result<VariantResult, Box<dyn Error>> {
    let world = World::open(&options.database_url, scenario.network.delay_ms).await?;
    let played = play(&world, scenario, variant, town, options).await;
    world.close(options.keeps_database).await?;
    played
}

async fn play(
    world: &World,
    scenario: &Scenario,
    variant: &Variant,
    town: &Town,
    options: &Options,
) -> Result<VariantResult, Box<dyn Error>> {
    let started = Instant::now();
    let mut settings = scenario.settings.clone();
    settings.extend(variant.settings.clone());
    world.admin.publish(&settings).await?;
    add_points(world, scenario, town).await?;
    let mut players = create_players(scenario, town);
    let observer = Observer::arrive(world, town).await?;
    let mut reviewers = Reviewers::new(scenario);
    let (mut waiting, mut runs) = (Vec::new(), Vec::new());
    let (mut days, mut snapshots) = (Vec::new(), Vec::new());
    for day in 0..scenario.days {
        world.log.start_day(day + 1);
        let today = Today {
            world,
            town,
            scenario,
            day,
        };
        let first_new = runs.len();
        live_through(today, &mut players, &mut waiting, &mut runs).await;
        reviewers.review(today, &players, &runs).await;
        let (summary, snapshot) = observer.look(today, &players, &runs[first_new..]).await?;
        check_evening(today, &observer, &players, &snapshot).await;
        if !options.is_quiet {
            eprintln!("{}", summary.line(&variant.name, scenario.days));
        }
        days.push(summary);
        snapshots.push(snapshot);
        world.let_a_day_pass().await?;
        for upload in &mut waiting {
            let run = Arc::make_mut(&mut upload.run);
            *run = moved_in_time(run.clone(), -MS_PER_DAY);
        }
    }
    let outcome = findings::read(world, &players, &runs, &snapshots).await?;
    let mut result = VariantResult {
        name: variant.name.clone(),
        settings,
        seconds: started.elapsed().as_secs_f64(),
        days,
        snapshots,
        players: outcome.players,
        cheats: outcome.cheats,
        honest: outcome.honest,
        speeds: world.log.speeds(),
        slowest_five_percent_ms: world.log.slowest_five_percent_ms(),
        problem_count: world.log.problem_count(),
        problems: world.log.problems(),
        goals: Vec::new(),
    };
    result.goals = check_goals(&scenario.goals, &result);
    Ok(result)
}

async fn add_points(world: &World, scenario: &Scenario, town: &Town) -> Result<(), Box<dyn Error>> {
    let mut dice = Dice::new(scenario.seed, "points");
    for number in 1..=scenario.strategic_points {
        let node = town.random_home(scenario.town_radius_km * METERS_PER_KM, &mut dice);
        let position = town.network.position(node);
        let point = StrategicPointChange {
            name: format!("Point {number}"),
            latitude: position.lat(),
            longitude: position.lng(),
        };
        world
            .admin
            .add_point(&point)
            .await
            .map_err(|refusal| format!("no strategic point was added: {refusal:?}"))?;
    }
    Ok(())
}

async fn live_through(
    today: Today<'_>,
    players: &mut [Player],
    waiting: &mut Vec<Upload>,
    runs: &mut Vec<UploadedRun>,
) {
    let limit = today.scenario.concurrency;
    for player in players.iter_mut() {
        if player.leaves_on_day.is_some_and(|last| today.day >= last) {
            player.is_playing = false;
            player.has_left = true;
        }
    }
    stream::iter(players.iter_mut().filter(|player| player.is_due(today.day)))
        .for_each_concurrent(limit, |player| join(today, player))
        .await;
    waiting.extend(record_day(today, players).await);
    let (mut due, later): (Vec<Upload>, Vec<Upload>) = std::mem::take(waiting)
        .into_iter()
        .partition(|upload| upload.due_day <= today.day);
    *waiting = later;
    due.retain(|upload| players[upload.player].is_playing);
    for upload in &mut due {
        upload.token = players[upload.player].sender_token();
    }
    due.sort_by_key(|upload| {
        let copies = upload.cheat.is_some_and(Cheat::needs_other_player);
        (copies, upload.run.finished_at_ms)
    });
    let uploaded: Vec<Option<UploadedRun>> = stream::iter(due)
        .map(|next| upload(today, next))
        .buffered(limit)
        .collect()
        .await;
    for run in uploaded.into_iter().flatten() {
        players[run.player].runs.push(KnownRun {
            run_id: run.run_id,
            is_deleted: false,
        });
        runs.push(run);
    }
    stream::iter(players.iter_mut())
        .for_each_concurrent(limit, |player| run_errands(today, player))
        .await;
    let mischief = today.scenario.mischief_per_day.round() as usize;
    let players: &[Player] = players;
    stream::iter(0..mischief)
        .for_each_concurrent(limit, |turn| cause_mischief(today, players, turn))
        .await;
}
