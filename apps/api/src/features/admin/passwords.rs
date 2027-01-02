use super::error::{AdminError, AdminErrorCode};
use crate::shared::api_error::ApiError;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use std::sync::LazyLock;
use tokio::{sync::Semaphore, task::spawn_blocking};

const MIN_PASSWORD_LENGTH: usize = 12;
const MAX_PASSWORD_LENGTH: usize = 200;
const HASHES_AT_A_TIME: usize = 2;

static HASHING: Semaphore = Semaphore::const_new(HASHES_AT_A_TIME);
static HASH_OF_NOBODY: LazyLock<Option<String>> = LazyLock::new(|| hash_now("").ok());

pub async fn hash(name: &str, password: String) -> Result<String, AdminError> {
    let length = password.chars().count();
    let has_good_length = (MIN_PASSWORD_LENGTH..=MAX_PASSWORD_LENGTH).contains(&length);
    if !has_good_length || password.to_lowercase().contains(name) {
        return Err(AdminErrorCode::PasswordTooWeak.into());
    }
    let _permit = HASHING.acquire().await.map_err(ApiError::unavailable)?;
    let hash = spawn_blocking(move || hash_now(&password))
        .await
        .map_err(ApiError::unavailable)?
        .map_err(ApiError::unavailable)?;
    Ok(hash)
}

pub async fn is_correct(hash: Option<String>, password: String) -> Result<bool, AdminError> {
    if password.chars().count() > MAX_PASSWORD_LENGTH {
        return Ok(false);
    }
    let _permit = HASHING.acquire().await.map_err(ApiError::unavailable)?;
    let is_correct = spawn_blocking(move || match hash {
        Some(hash) => matches(&hash, &password),
        None => {
            let _ = HASH_OF_NOBODY
                .as_deref()
                .map(|hash| matches(hash, &password));
            false
        }
    })
    .await
    .map_err(ApiError::unavailable)?;
    Ok(is_correct)
}

fn hash_now(password: &str) -> Result<String, argon2::password_hash::Error> {
    Ok(Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string())
}

fn matches(hash: &str, password: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok()
    })
}
