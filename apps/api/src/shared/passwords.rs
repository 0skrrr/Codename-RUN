use super::api_error::ApiError;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use std::sync::LazyLock;
use tokio::{sync::Semaphore, task::spawn_blocking};

const HASHES_AT_A_TIME: usize = 2;

static HASHING: Semaphore = Semaphore::const_new(HASHES_AT_A_TIME);
static HASH_OF_NOBODY: LazyLock<Option<String>> = LazyLock::new(|| hash_now("").ok());

pub async fn hash(password: String) -> Result<String, ApiError> {
    let _permit = HASHING.acquire().await.map_err(ApiError::unavailable)?;
    spawn_blocking(move || hash_now(&password))
        .await
        .map_err(ApiError::unavailable)?
        .map_err(ApiError::unavailable)
}

pub async fn is_correct(hash: Option<String>, password: String) -> Result<bool, ApiError> {
    let _permit = HASHING.acquire().await.map_err(ApiError::unavailable)?;
    spawn_blocking(move || match hash {
        Some(hash) => matches(&hash, &password),
        None => {
            let _ = HASH_OF_NOBODY
                .as_deref()
                .map(|hash| matches(hash, &password));
            false
        }
    })
    .await
    .map_err(ApiError::unavailable)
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
