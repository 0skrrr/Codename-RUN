use super::{attempts, attempts::Limit, names::PlayerName, token::PlayerToken};
use crate::shared::{api_error::ApiError, passwords};
use codename_run_api_contract::{
    ErrorCode, MAX_PASSWORD_CHARACTERS, MIN_PASSWORD_CHARACTERS, PlayerId, Secret,
};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};

const SIGN_IN_LIMIT: Limit = Limit {
    attempts: 10,
    minutes: 15,
};
const RECOVERY_CODE_CHARACTERS: usize = 20;
const RECOVERY_CODE_GROUP: usize = 5;

const FIND_ACCOUNT: &str =
    "SELECT id, password_hash, recovery_hash FROM players WHERE name_key = $1";
const FIND_ACCOUNT_OF_PLAYER: &str = "SELECT name_key FROM players WHERE id = $1";

#[derive(FromRow)]
struct Account {
    id: PlayerId,
    password_hash: String,
    recovery_hash: Vec<u8>,
}

pub async fn hash_new_password(name_key: &str, password: Secret) -> Result<String, ApiError> {
    let length = password.0.chars().count();
    let has_good_length = (MIN_PASSWORD_CHARACTERS..=MAX_PASSWORD_CHARACTERS).contains(&length);
    if !has_good_length || password.0.to_lowercase().contains(name_key) {
        return Err(ApiError(ErrorCode::WeakPassword));
    }
    passwords::hash(password.0).await
}

pub fn new_recovery_code() -> Result<(Secret, Vec<u8>), ApiError> {
    let digits = PlayerToken::generate()
        .map_err(ApiError::unavailable)?
        .into_text()[..RECOVERY_CODE_CHARACTERS]
        .to_owned();
    let hash = recovery_hash(&digits);
    let groups: Vec<&str> = (0..RECOVERY_CODE_CHARACTERS)
        .step_by(RECOVERY_CODE_GROUP)
        .map(|start| &digits[start..start + RECOVERY_CODE_GROUP])
        .collect();
    Ok((Secret(groups.join("-")), hash))
}

fn recovery_hash(code: &str) -> Vec<u8> {
    let digits: String = code
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|digit| digit.to_ascii_lowercase())
        .collect();
    Sha256::digest(digits).to_vec()
}

pub async fn player_with_password(
    pool: &PgPool,
    name: &str,
    password: Secret,
) -> Result<PlayerId, ApiError> {
    let name = known_form(name)?;
    let subject = subject(&name.key);
    attempts::use_one(pool, &subject, SIGN_IN_LIMIT).await?;
    let account = find(pool, &name.key).await?;
    let hash = account.as_ref().map(|found| found.password_hash.clone());
    let is_too_long = password.0.chars().count() > MAX_PASSWORD_CHARACTERS;
    let is_correct = !is_too_long && passwords::is_correct(hash, password.0).await?;
    let account = account
        .filter(|_| is_correct)
        .ok_or(ApiError(ErrorCode::WrongCredentials))?;
    attempts::forget(pool, &subject).await?;
    Ok(account.id)
}

pub async fn player_with_recovery_code(
    pool: &PgPool,
    name: &str,
    code: &Secret,
) -> Result<PlayerId, ApiError> {
    let name = known_form(name)?;
    attempts::use_one(pool, &subject(&name.key), SIGN_IN_LIMIT).await?;
    find(pool, &name.key)
        .await?
        .filter(|account| account.recovery_hash == recovery_hash(&code.0))
        .map(|account| account.id)
        .ok_or(ApiError(ErrorCode::WrongCredentials))
}

pub async fn check_password_of(
    pool: &PgPool,
    player_id: PlayerId,
    password: Secret,
) -> Result<String, ApiError> {
    let name_key = name_key_of(pool, player_id)
        .await?
        .ok_or(ApiError(ErrorCode::AccountNeeded))?;
    player_with_password(pool, &name_key, password).await?;
    Ok(name_key)
}

pub async fn name_key_of(pool: &PgPool, player_id: PlayerId) -> Result<Option<String>, ApiError> {
    Ok(sqlx::query_scalar(FIND_ACCOUNT_OF_PLAYER)
        .bind(player_id)
        .fetch_one(pool)
        .await?)
}

async fn find(pool: &PgPool, name_key: &str) -> Result<Option<Account>, ApiError> {
    Ok(sqlx::query_as(FIND_ACCOUNT)
        .bind(name_key)
        .fetch_optional(pool)
        .await?)
}

fn known_form(name: &str) -> Result<PlayerName, ApiError> {
    PlayerName::parse(name).map_err(|_| ApiError(ErrorCode::WrongCredentials))
}

fn subject(name_key: &str) -> String {
    format!("sign-in:{name_key}")
}
