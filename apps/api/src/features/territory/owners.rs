use crate::shared::api_error::ApiError;
use codename_run_api_contract::{PlayerId, PublicPlayer};
use sqlx::{FromRow, PgExecutor};

const COUNT_HEXES: &str = "SELECT count(*) FROM hexes WHERE owner_id = $1";

#[derive(Debug, Clone, FromRow)]
pub struct Owner {
    pub owner_id: PlayerId,
    pub owner_number: i32,
    pub owner_name: Option<String>,
}

impl Owner {
    pub fn seen_by(self, viewer: PlayerId) -> PublicPlayer {
        PublicPlayer {
            is_me: self.owner_id == viewer,
            player_id: self.owner_id,
            number: self.owner_number,
            name: self.owner_name,
        }
    }
}

pub async fn count_hexes(
    executor: impl PgExecutor<'_>,
    player_id: PlayerId,
) -> Result<i64, ApiError> {
    Ok(sqlx::query_scalar(COUNT_HEXES)
        .bind(player_id)
        .fetch_one(executor)
        .await?)
}
