use super::{Today, player::app_version, recording_day::Upload};
use crate::{
    features::{
        scenarios::Cheat,
        world::{Call, ProblemKind},
    },
    shared::random::Dice,
};
use axum::http::{Method, StatusCode};
use codename_run_api_contract::{
    Activity, Client, ErrorCode, FinishedRun, RunId, RunKind, RunResult, RunStatus, run_path,
    run_result_path,
};
use std::time::Duration;

const RESULT_TRIES: usize = 40;
const RESULT_PAUSE: Duration = Duration::from_millis(250);

pub struct UploadedRun {
    pub player: usize,
    pub run_id: RunId,
    pub day: u32,
    pub cheat: Option<Cheat>,
    pub activity: Activity,
    pub kind: RunKind,
    pub has_steps: bool,
    pub first_result: RunResult,
}

pub async fn upload(today: Today<'_>, upload: Upload) -> Option<UploadedRun> {
    let mut dice = Dice::new(today.scenario.seed, (upload.run_id, "network"));
    let trouble = &today.scenario.network;
    let client = Client {
        platform: upload.run.platform,
        version: app_version(),
    };
    let body = serde_json::to_vec(upload.run.as_ref()).ok()?;
    let is_doubled = dice.is_lucky(trouble.double_upload_percent);
    let has_lost_answer = dice.is_lucky(trouble.lost_answer_percent);
    let call = || {
        Call::new(Method::PUT, "upload run", run_path(upload.run_id))
            .from(&upload.token.0, &client)
            .bytes(body.clone())
    };
    let web = &today.world.web;
    if is_doubled {
        let (first, second) = (call(), call());
        let (first, second) = tokio::join!(web.send(&first), web.send(&second));
        let statuses = [first, second].map(|answer| answer.ok().map(|answer| answer.status));
        check_once_stored(today, statuses);
    } else {
        web.ask::<()>(call()).await.ok()?;
    }
    if has_lost_answer {
        let again = web.send(&call()).await.ok()?;
        if again.status != StatusCode::OK {
            let detail = format!("a repeated upload answered {}", again.status);
            today.world.log.report(ProblemKind::BrokenRule, detail);
        }
    }
    let first_result = result_of(today, &upload, &client).await?;
    Some(UploadedRun {
        player: upload.player,
        run_id: upload.run_id,
        day: upload.day,
        cheat: upload.cheat,
        activity: upload.run.activity.unwrap_or_default(),
        kind: upload.run.kind.unwrap_or_default(),
        has_steps: has_steps(&upload.run),
        first_result,
    })
}

fn has_steps(run: &FinishedRun) -> bool {
    run.segments
        .iter()
        .flat_map(|segment| &segment.points)
        .any(|point| point.steps_per_minute.is_some())
}

fn check_once_stored(today: Today<'_>, mut statuses: [Option<StatusCode>; 2]) {
    statuses.sort();
    if statuses != [Some(StatusCode::OK), Some(StatusCode::CREATED)] {
        let detail = format!("two uploads of one run at once answered {statuses:?}");
        today.world.log.report(ProblemKind::BrokenRule, detail);
    }
}

async fn result_of(today: Today<'_>, upload: &Upload, client: &Client) -> Option<RunResult> {
    for _ in 0..RESULT_TRIES {
        let call = Call::new(Method::GET, "run result", run_result_path(upload.run_id))
            .from(&upload.token.0, client)
            .may_refuse(&[ErrorCode::RunNotFound]);
        let result: RunResult = today.world.web.ask(call).await.ok()?;
        if result.status != RunStatus::Processing {
            return Some(result);
        }
        tokio::time::sleep(RESULT_PAUSE).await;
    }
    let detail = format!("run {} was never scored", upload.run_id);
    today.world.log.report(ProblemKind::BrokenRule, detail);
    None
}
