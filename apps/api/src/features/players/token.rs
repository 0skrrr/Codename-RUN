use crate::shared::api_error::ApiError;
use codename_run_api_contract::{PlayerId, Secret};
use sha2::{Digest, Sha256};
use sqlx::PgExecutor;
use std::fmt::Write;

const TOKEN_BYTES: usize = 32;
const TOKEN_CHARACTERS: usize = TOKEN_BYTES * 2;

const INSERT_TOKEN: &str =
    "INSERT INTO player_tokens (token_hash, player_id, device) VALUES ($1, $2, $3)";

pub struct PlayerToken(String);

#[derive(Clone, Copy)]
pub enum Device {
    App,
    Watch,
}

impl Device {
    fn name(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Watch => "watch",
        }
    }
}

pub async fn issue(
    executor: impl PgExecutor<'_>,
    player_id: PlayerId,
    device: Device,
) -> Result<Secret, ApiError> {
    let token = PlayerToken::generate().map_err(ApiError::unavailable)?;
    sqlx::query(INSERT_TOKEN)
        .bind(token.hash())
        .bind(player_id)
        .bind(device.name())
        .execute(executor)
        .await?;
    Ok(Secret(token.into_text()))
}

impl PlayerToken {
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut bytes = [0; TOKEN_BYTES];
        getrandom::fill(&mut bytes)?;
        let mut text = String::with_capacity(TOKEN_CHARACTERS);
        for byte in bytes {
            let _ = write!(text, "{byte:02x}");
        }
        Ok(Self(text))
    }

    pub fn parse(text: &str) -> Option<Self> {
        let is_valid =
            text.len() == TOKEN_CHARACTERS && text.bytes().all(|byte| byte.is_ascii_hexdigit());
        is_valid.then(|| Self(text.to_owned()))
    }

    pub fn hash(&self) -> Vec<u8> {
        Sha256::digest(&self.0).to_vec()
    }

    pub fn into_text(self) -> String {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_a_different_valid_token_every_time() {
        let first = PlayerToken::generate().unwrap();
        let second = PlayerToken::generate().unwrap();

        assert_ne!(first.hash(), second.hash());
        assert!(PlayerToken::parse(&first.into_text()).is_some());
    }

    #[test]
    fn rejects_other_text() {
        for text in ["", "abc", &"g".repeat(64), &"a".repeat(65)] {
            assert!(PlayerToken::parse(text).is_none(), "{text}");
        }
    }
}
