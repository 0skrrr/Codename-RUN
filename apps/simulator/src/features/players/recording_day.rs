use super::{
    Today,
    planning::{Trip, plan_trip},
    player::{Player, app_version},
};
use crate::{
    features::{
        recordings::{
            CheatSources, Moment, Mover, Phone, cheated_recording, ended_at, move_along, record,
        },
        scenarios::Cheat,
        world::{Call, backdate_start_code},
    },
    shared::{
        geo::{MS_PER_DAY, MS_PER_HOUR, MS_PER_MINUTE, now_ms},
        random::Dice,
    },
};
use axum::http::Method;
use codename_run_api_contract::{
    Activity, FinishedRun, Platform, PlayerId, RUN_STARTS_PATH, RunId, RunKind, RunStart, Secret,
};
use futures_util::{StreamExt, stream};
use std::sync::Arc;

const HOURS_PER_DAY: f64 = 24.0;
const LATEST_FINISH_HOUR: f64 = 23.5;
const EARLIEST_FINISH_HOUR: f64 = 5.0;
const MAX_HONEST_AGE_HOURS: f64 = 46.0;
const OLD_RUN_MS: i64 = 60 * MS_PER_HOUR;
const JUMP_MS: i64 = 10 * MS_PER_MINUTE;
const GARMIN_SAMPLE_SECONDS: f64 = 3.0;
const FRIEND_DELAY_MS: i64 = 4000;

pub struct Upload {
    pub player: usize,
    pub player_id: PlayerId,
    pub token: Secret,
    pub run_id: RunId,
    pub cheat: Option<Cheat>,
    pub day: u32,
    pub due_day: u32,
    pub run: Arc<FinishedRun>,
}

struct Outing {
    moments: Vec<Moment>,
    kind: RunKind,
    finished_at_ms: i64,
    finish_hour: f64,
}

pub async fn record_day(today: Today<'_>, players: &mut [Player]) -> Vec<Upload> {
    let limit = today.scenario.concurrency;
    let plans: Vec<(usize, Option<(Trip, f64)>)> = stream::iter(players.iter_mut())
        .map(|player| async move {
            let is_follower = player.friend.is_some();
            let wants = player.is_playing
                && !is_follower
                && player
                    .dice
                    .is_lucky(player.persona.runs_per_week / 7.0 * 100.0);
            if !wants {
                return (player.index, None);
            }
            let trip = plan_trip(today, player).await;
            let kmh = player.dice.between(player.persona.kmh);
            (
                player.index,
                Some((trip, kmh)).filter(|(trip, _)| trip.path.len() > 1),
            )
        })
        .buffered(limit)
        .collect()
        .await;
    let mut uploads = Vec::new();
    for (index, plan) in plans
        .iter()
        .filter_map(|(index, plan)| Some((*index, plan.as_ref()?)))
    {
        if !players[index].is_cheater() {
            uploads.extend(honest_uploads(today, players, index, plan));
        }
    }
    let honest = uploads.len();
    for (index, plan) in plans
        .iter()
        .filter_map(|(index, plan)| Some((*index, plan.as_ref()?)))
    {
        if players[index].is_cheater() {
            let new = cheating_uploads(today, &mut players[index], plan, &uploads[..honest]);
            uploads.extend(new);
        }
    }
    add_start_codes(today, players, &mut uploads).await;
    uploads
}

fn outing(player: &mut Player, (trip, kmh): &(Trip, f64)) -> Outing {
    let mover = match player.persona.activity {
        Activity::Run => Mover::on_foot(*kmh),
        Activity::Ride => Mover::on_bike(*kmh),
    };
    let finish_hour = (player.persona.usual_hour
        + player.persona.hour_spread * player.dice.between([-1.0, 1.0]))
    .clamp(EARLIEST_FINISH_HOUR, LATEST_FINISH_HOUR);
    let hours_ago = HOURS_PER_DAY - finish_hour;
    Outing {
        moments: move_along(&trip.path, &mover, &mut player.dice),
        kind: trip.kind,
        finished_at_ms: now_ms() - (hours_ago * MS_PER_HOUR as f64) as i64,
        finish_hour,
    }
}

fn phone_of(today: Today<'_>, player: &Player) -> Phone {
    let is_watch = player.persona.platform == Platform::Garmin;
    Phone {
        platform: player.persona.platform,
        app_version: app_version(),
        reception: Some(player.persona.reception),
        has_step_sensor: player.persona.has_step_sensor,
        is_mocking: false,
        sample_seconds: if is_watch {
            today.scenario.sample_seconds.max(GARMIN_SAMPLE_SECONDS)
        } else {
            today.scenario.sample_seconds
        },
    }
}

fn recording_of(today: Today<'_>, player: &mut Player, outing: &Outing) -> FinishedRun {
    let phone = phone_of(today, player);
    let run = record(
        &outing.moments,
        player.persona.activity,
        outing.kind,
        &phone,
        player.persona.pause_percent,
        &mut player.dice,
    );
    ended_at(run, outing.finished_at_ms)
}

fn upload_of(
    today: Today<'_>,
    player: &mut Player,
    run: FinishedRun,
    cheat: Option<Cheat>,
    delay_days: u32,
) -> Upload {
    let run = Arc::new(run);
    player.remember(run.clone());
    Upload {
        player: player.index,
        player_id: player.id,
        token: player.sender_token(),
        run_id: player.dice.uuid(),
        cheat,
        day: today.day,
        due_day: today.day + delay_days,
        run,
    }
}

fn honest_uploads(
    today: Today<'_>,
    players: &mut [Player],
    index: usize,
    plan: &(Trip, f64),
) -> Vec<Upload> {
    let outing = outing(&mut players[index], plan);
    let followers: Vec<usize> = players
        .iter()
        .filter(|other| other.friend == Some(index) && other.is_playing)
        .map(|other| other.index)
        .collect();
    let mut uploads = Vec::new();
    for (place, runner) in [index].into_iter().chain(followers).enumerate() {
        let player = &mut players[runner];
        let delay = player.dice.between(player.persona.upload_delay_hours);
        let run = recording_of(today, player, &outing);
        let later = FRIEND_DELAY_MS * place as i64;
        let run = crate::features::recordings::moved_in_time(run, later);
        let days = delay_days(outing.finish_hour, delay);
        uploads.push(upload_of(today, player, run, None, days));
    }
    uploads
}

fn delay_days(finish_hour: f64, delay_hours: f64) -> u32 {
    let wanted = ((finish_hour + delay_hours) / HOURS_PER_DAY).floor();
    let first_evening = HOURS_PER_DAY - finish_hour;
    let allowed = ((MAX_HONEST_AGE_HOURS - first_evening) / HOURS_PER_DAY).floor();
    wanted.min(allowed).max(0.0) as u32
}

fn cheating_uploads(
    today: Today<'_>,
    player: &mut Player,
    plan: &(Trip, f64),
    honest: &[Upload],
) -> Vec<Upload> {
    let outing = outing(player, plan);
    let cheat = player.cheat_of_today();
    let own_earlier = player.recordings.back().cloned();
    let phone = phone_of(today, player);
    let victim = victim_of(honest, &mut player.dice);
    let recording = cheat.and_then(|cheat| {
        let sources = CheatSources {
            path: &plan.0.path,
            kmh: plan.1,
            own_earlier: own_earlier.as_deref(),
            of_other: victim,
        };
        cheated_recording(cheat, &sources, &phone, &mut player.dice).map(|run| (cheat, run))
    });
    let Some((cheat, run)) = recording else {
        let run = recording_of(today, player, &outing);
        return vec![upload_of(today, player, run, None, 0)];
    };
    let finished_at_ms = match cheat {
        Cheat::SharesRecording => run.finished_at_ms,
        Cheat::UploadsOldRun => outing.finished_at_ms - OLD_RUN_MS,
        Cheat::UploadsFutureRun => now_ms() + MS_PER_DAY,
        _ => outing.finished_at_ms,
    };
    let run = ended_at(run, finished_at_ms);
    if cheat != Cheat::JumpsToOtherTown {
        return vec![upload_of(today, player, run, Some(cheat), 0)];
    }
    let first = ended_at(
        recording_of(today, player, &outing),
        run.started_at_ms - JUMP_MS,
    );
    vec![
        upload_of(today, player, first, None, 0),
        upload_of(today, player, run, Some(cheat), 0),
    ]
}

fn victim_of<'a>(honest: &'a [Upload], dice: &mut Dice) -> Option<&'a FinishedRun> {
    let runs: Vec<&Upload> = honest
        .iter()
        .filter(|upload| upload.run.activity == Some(Activity::Run))
        .filter(|upload| upload.run.kind == Some(RunKind::Territory))
        .collect();
    dice.pick(&runs).map(|upload| upload.run.as_ref())
}

async fn add_start_codes(today: Today<'_>, players: &[Player], uploads: &mut [Upload]) {
    for upload in uploads {
        let player = &players[upload.player];
        if player.persona.platform == Platform::Garmin {
            continue;
        }
        let call = Call::new(Method::POST, "start run", RUN_STARTS_PATH)
            .from(&player.token.0, &player.client);
        let Ok(start) = today.world.web.ask::<RunStart>(call).await else {
            continue;
        };
        let pool = today.world.database.pool();
        let at_ms = upload.run.started_at_ms.max(now_ms() - 3 * MS_PER_DAY);
        if backdate_start_code(pool, start.start_code, at_ms)
            .await
            .is_ok()
        {
            Arc::make_mut(&mut upload.run).start_code = Some(start.start_code);
        }
    }
}
