use super::{
    authentication::{AuthenticatedPlayer, CurrentSession},
    credentials,
    names::PlayerName,
    removal,
    token::{self, Device},
};
use crate::{
    features::game,
    shared::{api_error::ApiError, database::Database, json_body::JsonBody},
};
use axum::{Json, extract::State, http::StatusCode};
use codename_run_api_contract::{
    ChangeName, ChangePassword, CreatedAccount, Credentials, DeleteAccount, ErrorCode, PlayerId,
    RecoverAccount, RecoveredAccount, SignedIn,
};
use sqlx::PgPool;

const CREATE_ACCOUNT: &str = "
    UPDATE players SET name = $2, name_key = $3, password_hash = $4, recovery_hash = $5
    WHERE id = $1 AND name IS NULL
";
const CHANGE_NAME: &str =
    "UPDATE players SET name = $2, name_key = $3 WHERE id = $1 AND name IS NOT NULL";
const CHANGE_PASSWORD: &str = "UPDATE players SET password_hash = $2 WHERE id = $1";
const REPLACE_CREDENTIALS: &str =
    "UPDATE players SET password_hash = $2, recovery_hash = $3 WHERE id = $1";
const SIGN_OUT: &str = "DELETE FROM player_tokens WHERE id = $1";
const SIGN_OUT_OTHERS: &str = "DELETE FROM player_tokens WHERE player_id = $1 AND id <> $2";
const SIGN_OUT_EVERYWHERE: &str = "DELETE FROM player_tokens WHERE player_id = $1";

pub async fn create_account(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    JsonBody(wanted): JsonBody<Credentials>,
) -> Result<(StatusCode, Json<CreatedAccount>), ApiError> {
    let pool = database.pool().await?;
    let name = PlayerName::parse(&wanted.name)?;
    if credentials::name_key_of(pool, player_id).await?.is_some() {
        return Err(ApiError(ErrorCode::AccountExists));
    }
    let password_hash = credentials::hash_new_password(&name.key, wanted.password).await?;
    let (recovery_code, recovery_hash) = credentials::new_recovery_code()?;
    let mut transaction = pool.begin().await?;
    game::lock(&mut transaction).await?;
    let created = sqlx::query(CREATE_ACCOUNT)
        .bind(player_id)
        .bind(name.shown)
        .bind(name.key)
        .bind(password_hash)
        .bind(recovery_hash)
        .execute(&mut *transaction)
        .await
        .map_err(name_taken)?;
    if created.rows_affected() == 0 {
        return Err(ApiError(ErrorCode::AccountExists));
    }
    game::mark_changed(&mut transaction).await?;
    transaction.commit().await?;
    Ok((StatusCode::CREATED, Json(CreatedAccount { recovery_code })))
}

pub async fn change_name(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    JsonBody(wanted): JsonBody<ChangeName>,
) -> Result<StatusCode, ApiError> {
    let name = PlayerName::parse(&wanted.name)?;
    let mut transaction = database.pool().await?.begin().await?;
    game::lock(&mut transaction).await?;
    let changed = sqlx::query(CHANGE_NAME)
        .bind(player_id)
        .bind(name.shown)
        .bind(name.key)
        .execute(&mut *transaction)
        .await
        .map_err(name_taken)?;
    if changed.rows_affected() == 0 {
        return Err(ApiError(ErrorCode::AccountNeeded));
    }
    game::mark_changed(&mut transaction).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn name_taken(error: sqlx::Error) -> ApiError {
    let is_taken = error
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation());
    if is_taken {
        ApiError(ErrorCode::NameTaken)
    } else {
        error.into()
    }
}

pub async fn change_password(
    State(database): State<Database>,
    session: CurrentSession,
    JsonBody(wanted): JsonBody<ChangePassword>,
) -> Result<StatusCode, ApiError> {
    let pool = database.pool().await?;
    let player_id = session.player_id;
    let name_key = credentials::check_password_of(pool, player_id, wanted.current_password).await?;
    let hash = credentials::hash_new_password(&name_key, wanted.new_password).await?;
    let mut transaction = pool.begin().await?;
    sqlx::query(CHANGE_PASSWORD)
        .bind(player_id)
        .bind(hash)
        .execute(&mut *transaction)
        .await?;
    sqlx::query(SIGN_OUT_OTHERS)
        .bind(player_id)
        .bind(session.token_id)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn recover_account(
    State(database): State<Database>,
    JsonBody(wanted): JsonBody<RecoverAccount>,
) -> Result<Json<RecoveredAccount>, ApiError> {
    let pool = database.pool().await?;
    let player_id =
        credentials::player_with_recovery_code(pool, &wanted.name, &wanted.recovery_code).await?;
    let name = PlayerName::parse(&wanted.name)?;
    let hash = credentials::hash_new_password(&name.key, wanted.new_password).await?;
    let (recovery_code, recovery_hash) = credentials::new_recovery_code()?;
    let mut transaction = pool.begin().await?;
    sqlx::query(REPLACE_CREDENTIALS)
        .bind(player_id)
        .bind(hash)
        .bind(recovery_hash)
        .execute(&mut *transaction)
        .await?;
    sqlx::query(SIGN_OUT_EVERYWHERE)
        .bind(player_id)
        .execute(&mut *transaction)
        .await?;
    let token = token::issue(&mut *transaction, player_id, Device::App).await?;
    transaction.commit().await?;
    Ok(Json(RecoveredAccount {
        player_id,
        token,
        recovery_code,
    }))
}

pub async fn sign_in(
    State(database): State<Database>,
    JsonBody(given): JsonBody<Credentials>,
) -> Result<(StatusCode, Json<SignedIn>), ApiError> {
    let pool = database.pool().await?;
    let player_id = credentials::player_with_password(pool, &given.name, given.password).await?;
    let token = token::issue(pool, player_id, Device::App).await?;
    Ok((StatusCode::CREATED, Json(SignedIn { player_id, token })))
}

pub async fn sign_out(
    State(database): State<Database>,
    session: CurrentSession,
) -> Result<StatusCode, ApiError> {
    let pool = database.pool().await?;
    credentials::name_key_of(pool, session.player_id)
        .await?
        .ok_or(ApiError(ErrorCode::AccountNeeded))?;
    sqlx::query(SIGN_OUT)
        .bind(session.token_id)
        .execute(pool)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_account(
    State(database): State<Database>,
    AuthenticatedPlayer(player_id): AuthenticatedPlayer,
    JsonBody(given): JsonBody<DeleteAccount>,
) -> Result<StatusCode, ApiError> {
    let pool = database.pool().await?;
    confirm_deletion(pool, player_id, given).await?;
    let mut transaction = pool.begin().await?;
    removal::remove_player(&mut transaction, player_id).await?;
    transaction.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn confirm_deletion(
    pool: &PgPool,
    player_id: PlayerId,
    given: DeleteAccount,
) -> Result<(), ApiError> {
    if credentials::name_key_of(pool, player_id).await?.is_some() {
        let password = given
            .password
            .ok_or(ApiError(ErrorCode::WrongCredentials))?;
        credentials::check_password_of(pool, player_id, password).await?;
    }
    Ok(())
}
