use super::error::{AdminError, AdminErrorCode};
use crate::shared::passwords;

const MIN_PASSWORD_LENGTH: usize = 12;
const MAX_PASSWORD_LENGTH: usize = 200;

pub async fn hash(name: &str, password: String) -> Result<String, AdminError> {
    let length = password.chars().count();
    let has_good_length = (MIN_PASSWORD_LENGTH..=MAX_PASSWORD_LENGTH).contains(&length);
    if !has_good_length || password.to_lowercase().contains(name) {
        return Err(AdminErrorCode::PasswordTooWeak.into());
    }
    Ok(passwords::hash(password).await?)
}

pub async fn is_correct(hash: Option<String>, password: String) -> Result<bool, AdminError> {
    if password.chars().count() > MAX_PASSWORD_LENGTH {
        return Ok(false);
    }
    Ok(passwords::is_correct(hash, password).await?)
}
