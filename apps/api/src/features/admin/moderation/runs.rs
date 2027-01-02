use super::{ListQuery, PathInput, QueryInput, from_path, from_query, player_label, write_log};
use crate::features::{
    admin::{
        AdminState,
        error::{AdminError, Input},
        log::Action,
        note::{Explanation, Note},
        session::SignedInAdmin,
    },
    moderation, scoring,
};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::{
    HeldRunDetail, HeldRunList, PlayerId, ReviewDecision, RunId, RunResult,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    decision: ReviewDecision,
    note: Note,
}

pub async fn list_held(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
    query: QueryInput<ListQuery>,
) -> Result<Json<HeldRunList>, AdminError> {
    let offset = from_query(query)?.offset;
    let mut connection = state.database.pool().await?.acquire().await?;
    Ok(Json(
        moderation::list_held_runs(&mut connection, offset).await?,
    ))
}

pub async fn read_held(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<(PlayerId, RunId)>,
) -> Result<Json<HeldRunDetail>, AdminError> {
    let (player_id, run_id) = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    let run = moderation::read_held_run(&mut transaction, player_id, run_id).await?;
    let player = player_label(&mut transaction, player_id).await?;
    let (action, note) = (Action::HeldRunOpened, Note::default());
    write_log(&mut transaction, &admin, action, &player, &note).await?;
    transaction.commit().await?;
    Ok(Json(run))
}

pub async fn decide(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<(PlayerId, RunId)>,
    Input(Decision { decision, note }): Input<Decision>,
) -> Result<Json<RunResult>, AdminError> {
    let (player_id, run_id) = from_path(path)?;
    let action = match decision {
        ReviewDecision::Approve => Action::RunApproved,
        ReviewDecision::Reject => Action::RunRejected,
    };
    let mut transaction = state.database.pool().await?.begin().await?;
    moderation::decide_held_run(&mut transaction, player_id, run_id, decision).await?;
    let player = player_label(&mut transaction, player_id).await?;
    write_log(&mut transaction, &admin, action, &player, &note).await?;
    transaction.commit().await?;
    let result = scoring::read_result(state.database.pool().await?, player_id, run_id).await?;
    Ok(Json(result))
}

pub async fn revoke(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<(PlayerId, RunId)>,
    Input(Explanation { note }): Input<Explanation>,
) -> Result<StatusCode, AdminError> {
    let (player_id, run_id) = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    moderation::revoke_run(&mut transaction, player_id, run_id).await?;
    let player = player_label(&mut transaction, player_id).await?;
    let action = Action::RunRevoked;
    write_log(&mut transaction, &admin, action, &player, &note).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
