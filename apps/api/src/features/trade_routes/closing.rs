use crate::shared::api_error::ApiError;
use codename_run_api_contract::PlayerId;
use sqlx::PgConnection;
use uuid::Uuid;

const ROUTES_TO_PLAYER: &str = "SELECT id FROM trade_routes WHERE destination_player_id = $1";
const ROUTES_TO_POINT: &str = "SELECT id FROM trade_routes WHERE destination_point_id = $1";
const ROUTES_OF_BASE: &str =
    "SELECT id FROM trade_routes WHERE destination_player_id = $1 OR player_id = $1";
const RETURN_GOODS: &str = "
    UPDATE players SET goods = goods + returned.amount
    FROM (
        SELECT trade_routes.player_id, sum(shipments.amount) AS amount
        FROM shipments JOIN trade_routes ON trade_routes.id = shipments.route_id
        WHERE trade_routes.id = ANY($1) AND shipments.delivered_at IS NULL
        GROUP BY trade_routes.player_id
    ) returned
    WHERE returned.player_id = players.id
";
const DELETE_ROUTES: &str = "DELETE FROM trade_routes WHERE id = ANY($1)";

pub async fn close_routes_to_player(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<(), ApiError> {
    close_found(connection, ROUTES_TO_PLAYER, player_id).await
}

pub async fn close_routes_to_point(
    connection: &mut PgConnection,
    point_id: Uuid,
) -> Result<(), ApiError> {
    close_found(connection, ROUTES_TO_POINT, point_id).await
}

pub async fn close_routes_of_base(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<(), ApiError> {
    close_found(connection, ROUTES_OF_BASE, player_id).await
}

pub async fn close_route(connection: &mut PgConnection, route_id: Uuid) -> Result<(), ApiError> {
    close(connection, vec![route_id]).await
}

async fn close_found(
    connection: &mut PgConnection,
    search: &'static str,
    id: Uuid,
) -> Result<(), ApiError> {
    let routes: Vec<Uuid> = sqlx::query_scalar(search)
        .bind(id)
        .fetch_all(&mut *connection)
        .await?;
    close(connection, routes).await
}

async fn close(connection: &mut PgConnection, routes: Vec<Uuid>) -> Result<(), ApiError> {
    for statement in [RETURN_GOODS, DELETE_ROUTES] {
        sqlx::query(statement)
            .bind(&routes)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}
