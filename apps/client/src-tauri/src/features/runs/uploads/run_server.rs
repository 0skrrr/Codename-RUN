use crate::shared::server::{agent, endpoint};
use codename_run_api_contract::{
    ErrorCode, ErrorResponse, FinishedRun, PLAYERS_PATH, RegisteredPlayer, RunId, run_path,
};
use std::time::Duration;
use ureq::{
    Agent, Body,
    http::{Response, StatusCode},
};

const UPLOAD_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Stored,
    Refused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerProblem {
    Unreachable,
    Rejected(StatusCode),
}

pub struct RunServer {
    agent: Agent,
    url: String,
}

impl RunServer {
    pub fn new(url: &str) -> Self {
        Self {
            agent: agent(UPLOAD_TIMEOUT),
            url: url.to_owned(),
        }
    }

    pub fn register(&self) -> Result<String, ServerProblem> {
        let mut response = self
            .agent
            .post(endpoint(&self.url, PLAYERS_PATH))
            .send_empty()
            .map_err(|_| ServerProblem::Unreachable)?;
        if !response.status().is_success() {
            return Err(ServerProblem::Rejected(response.status()));
        }
        let player: RegisteredPlayer = response
            .body_mut()
            .read_json()
            .map_err(|_| ServerProblem::Unreachable)?;
        Ok(player.token)
    }

    pub fn upload(
        &self,
        token: &str,
        id: RunId,
        run: &FinishedRun,
    ) -> Result<Answer, ServerProblem> {
        let mut response = self
            .agent
            .put(endpoint(&self.url, &run_path(id)))
            .header("Authorization", bearer(token))
            .send_json(run)
            .map_err(|_| ServerProblem::Unreachable)?;
        if response.status().is_success() {
            return Ok(Answer::Stored);
        }
        match error_code(&mut response) {
            ErrorCode::InvalidRequest
            | ErrorCode::RunConflict
            | ErrorCode::RunDeleted
            | ErrorCode::RunTooLarge => Ok(Answer::Refused),
            _ => Err(ServerProblem::Rejected(response.status())),
        }
    }

    pub fn delete(&self, token: &str, id: RunId) -> Result<(), ServerProblem> {
        let mut response = self
            .agent
            .delete(endpoint(&self.url, &run_path(id)))
            .header("Authorization", bearer(token))
            .call()
            .map_err(|_| ServerProblem::Unreachable)?;
        if response.status().is_success() || error_code(&mut response) == ErrorCode::RunNotFound {
            return Ok(());
        }
        Err(ServerProblem::Rejected(response.status()))
    }
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

fn error_code(response: &mut Response<Body>) -> ErrorCode {
    response
        .body_mut()
        .read_json::<ErrorResponse>()
        .map_or(ErrorCode::Unknown, |error| error.code)
}
