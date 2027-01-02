use crate::{
    features::players::Zone,
    shared::{
        api_error::ApiError,
        positions::{box_around, center_of, hex_from_number},
    },
};
use codename_run_api_contract::{PlayerId, RunId};
use sqlx::PgConnection;

const OWN_HEXES_IN_BOX: &str = "SELECT hex FROM hexes WHERE owner_id = $1 AND center <@ $2";
const RELEASE_HEXES: &str = "DELETE FROM hexes WHERE owner_id = $1 AND hex = ANY($2)";

const RELEASE_CLAIMED_IN_RUN: &str = "
    DELETE FROM hexes USING hex_changes change
    WHERE change.id = hexes.change_id AND change.player_id = $1 AND change.run_id = $2
        AND change.previous_owner_id IS NULL
";
const RESTORE_CHANGED_IN_RUN: &str = "
    UPDATE hexes
    SET owner_id = change.previous_owner_id,
        strength_percent = change.previous_strength_percent,
        fades_at = greatest(hexes.fades_at, now() + interval '1 day'),
        change_id = NULL
    FROM hex_changes change
    WHERE change.id = hexes.change_id AND change.player_id = $1 AND change.run_id = $2
";

pub async fn release_hexes_in(
    connection: &mut PgConnection,
    player_id: PlayerId,
    zone: &Zone,
) -> Result<(), ApiError> {
    let near: Vec<i64> = sqlx::query_scalar(OWN_HEXES_IN_BOX)
        .bind(player_id)
        .bind(box_around(zone.center, zone.radius_meters))
        .fetch_all(&mut *connection)
        .await?;
    let mut inside = Vec::new();
    for hex in near {
        if zone.contains(center_of(hex_from_number(hex)?)) {
            inside.push(hex);
        }
    }
    sqlx::query(RELEASE_HEXES)
        .bind(player_id)
        .bind(inside)
        .execute(connection)
        .await?;
    Ok(())
}

pub async fn restore_before(
    connection: &mut PgConnection,
    player_id: PlayerId,
    run_id: RunId,
) -> Result<(), ApiError> {
    for statement in [RELEASE_CLAIMED_IN_RUN, RESTORE_CHANGED_IN_RUN] {
        sqlx::query(statement)
            .bind(player_id)
            .bind(run_id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}
