mod outbox;
#[cfg(test)]
mod tests;

pub use outbox::Outbox;

use super::error::RunError;
use crate::shared::{problem::Problem, server::GameServer};
use codename_run_api_contract::{ErrorCode, FinishedRun, RunId, run_path};
use outbox::UploadMark;
use serde::Serialize;
use ureq::http::Method;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadSummary {
    pub waiting: usize,
    pub refused: usize,
}

pub fn upload_waiting(outbox: &Outbox, server: &GameServer) -> Result<UploadSummary, RunError> {
    if outbox.has_work()?
        && let Err(problem) = send_all(outbox, server)?
    {
        eprintln!("Uploading stopped for now: {problem:?}");
    }
    outbox.summary()
}

fn send_all(outbox: &Outbox, server: &GameServer) -> Result<Result<(), Problem>, RunError> {
    if let Err(problem) = server.ensure_player() {
        return Ok(Err(problem));
    }
    for id in outbox.deletions()? {
        match delete(server, id) {
            Ok(()) => outbox.forget(id)?,
            Err(problem) => return Ok(Err(problem)),
        }
    }
    for id in outbox.waiting()? {
        let Some(run) = outbox.finished_run(id)? else {
            continue;
        };
        if run.check().is_err() {
            outbox.mark_sent(id, UploadMark::Refused)?;
            continue;
        }
        match upload(server, id, &run) {
            Ok(mark) => outbox.mark_sent(id, mark)?,
            Err(problem) => return Ok(Err(problem)),
        }
    }
    Ok(Ok(()))
}

fn upload(server: &GameServer, id: RunId, run: &FinishedRun) -> Result<UploadMark, Problem> {
    match server.send(Method::PUT, &run_path(id), run) {
        Ok(()) => Ok(UploadMark::Uploaded),
        Err(Problem::Refused(
            ErrorCode::InvalidRequest
            | ErrorCode::RunConflict
            | ErrorCode::RunDeleted
            | ErrorCode::RunTooLarge,
        )) => Ok(UploadMark::Refused),
        Err(problem) => Err(problem),
    }
}

fn delete(server: &GameServer, id: RunId) -> Result<(), Problem> {
    match server.delete(&run_path(id)) {
        Err(Problem::Refused(ErrorCode::RunNotFound)) => Ok(()),
        result => result,
    }
}
