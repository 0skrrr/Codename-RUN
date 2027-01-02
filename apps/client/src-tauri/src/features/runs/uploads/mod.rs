mod outbox;
mod run_server;
#[cfg(test)]
mod tests;

pub use outbox::Outbox;
pub use run_server::RunServer;

use super::error::RunError;
use outbox::UploadMark;
use run_server::{Answer, ServerProblem};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadSummary {
    pub waiting: usize,
    pub refused: usize,
}

pub fn upload_waiting(outbox: &Outbox, server: &RunServer) -> Result<UploadSummary, RunError> {
    if outbox.has_work()?
        && let Err(problem) = send_all(outbox, server)?
    {
        eprintln!("Uploading stopped for now: {problem:?}");
    }
    outbox.summary()
}

fn send_all(outbox: &Outbox, server: &RunServer) -> Result<Result<(), ServerProblem>, RunError> {
    let token = match outbox.token()? {
        Some(token) => token,
        None => match server.register() {
            Ok(token) => {
                outbox.save_token(&token)?;
                token
            }
            Err(problem) => return Ok(Err(problem)),
        },
    };
    for id in outbox.deletions()? {
        match server.delete(&token, id) {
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
        match server.upload(&token, id, &run) {
            Ok(Answer::Stored) => outbox.mark_sent(id, UploadMark::Uploaded)?,
            Ok(Answer::Refused) => outbox.mark_sent(id, UploadMark::Refused)?,
            Err(problem) => return Ok(Err(problem)),
        }
    }
    Ok(Ok(()))
}
