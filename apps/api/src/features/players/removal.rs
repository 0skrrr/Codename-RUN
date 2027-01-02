use crate::{
    features::{game, trade_routes},
    shared::api_error::ApiError,
};
use codename_run_api_contract::{ErrorCode, PlayerId};
use sqlx::PgConnection;

const DELETE_PLAYER: &str = "DELETE FROM players WHERE id = $1";

pub async fn remove_player(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<(), ApiError> {
    game::lock(connection).await?;
    trade_routes::close_routes_to_player(connection, player_id).await?;
    let deleted = sqlx::query(DELETE_PLAYER)
        .bind(player_id)
        .execute(&mut *connection)
        .await?;
    if deleted.rows_affected() == 0 {
        return Err(ApiError(ErrorCode::PlayerNotFound));
    }
    game::mark_changed(connection).await
}
