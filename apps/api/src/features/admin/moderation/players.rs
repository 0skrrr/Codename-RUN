use super::{PathInput, QueryInput, from_path, from_query, player_label, write_log};
use crate::features::{
    admin::{
        AdminState,
        error::{AdminError, Input},
        log::Action,
        note::{Explanation, Note},
        session::SignedInAdmin,
    },
    moderation,
};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::{PlayerDetail, PlayerId, PlayerOverview, ResetPassword};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchQuery {
    #[serde(default)]
    search: String,
    #[serde(default)]
    offset: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewName {
    name: String,
    note: Note,
}

pub async fn search(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
    query: QueryInput<SearchQuery>,
) -> Result<Json<Vec<PlayerOverview>>, AdminError> {
    let SearchQuery { search, offset } = from_query(query)?;
    let text = search.trim().to_lowercase();
    let mut connection = state.database.pool().await?.acquire().await?;
    Ok(Json(
        moderation::search_players(&mut connection, &text, offset).await?,
    ))
}

pub async fn read(
    State(state): State<AdminState>,
    _admin: SignedInAdmin,
    path: PathInput<PlayerId>,
) -> Result<Json<PlayerDetail>, AdminError> {
    let player_id = from_path(path)?;
    let mut connection = state.database.pool().await?.acquire().await?;
    Ok(Json(
        moderation::read_player(&mut connection, player_id).await?,
    ))
}

pub async fn suspend(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<PlayerId>,
    Input(Explanation { note }): Input<Explanation>,
) -> Result<StatusCode, AdminError> {
    let player_id = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    moderation::suspend_player(&mut transaction, player_id).await?;
    let player = player_label(&mut transaction, player_id).await?;
    let action = Action::PlayerSuspended;
    write_log(&mut transaction, &admin, action, &player, &note).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn restore(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<PlayerId>,
    Input(Explanation { note }): Input<Explanation>,
) -> Result<StatusCode, AdminError> {
    let player_id = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    moderation::restore_player(&mut transaction, player_id).await?;
    let player = player_label(&mut transaction, player_id).await?;
    let action = Action::PlayerRestored;
    write_log(&mut transaction, &admin, action, &player, &note).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn rename(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<PlayerId>,
    Input(NewName { name, note }): Input<NewName>,
) -> Result<StatusCode, AdminError> {
    let player_id = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    let player = player_label(&mut transaction, player_id).await?;
    moderation::rename_player(&mut transaction, player_id, &name).await?;
    let action = Action::PlayerRenamed;
    write_log(&mut transaction, &admin, action, &player, &note).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reset_password(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<PlayerId>,
    Input(Explanation { note }): Input<Explanation>,
) -> Result<Json<ResetPassword>, AdminError> {
    let player_id = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    let reset = moderation::reset_password(&mut transaction, player_id).await?;
    let player = player_label(&mut transaction, player_id).await?;
    let action = Action::PlayerPasswordReset;
    write_log(&mut transaction, &admin, action, &player, &note).await?;
    transaction.commit().await?;
    Ok(Json(reset))
}

pub async fn delete(
    State(state): State<AdminState>,
    admin: SignedInAdmin,
    path: PathInput<PlayerId>,
    Input(Explanation { note }): Input<Explanation>,
) -> Result<StatusCode, AdminError> {
    let player_id = from_path(path)?;
    let mut transaction = state.database.pool().await?.begin().await?;
    let player = player_label(&mut transaction, player_id).await?;
    moderation::delete_player(&mut transaction, player_id).await?;
    let action = Action::PlayerDeleted;
    write_log(&mut transaction, &admin, action, &player, &note).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
