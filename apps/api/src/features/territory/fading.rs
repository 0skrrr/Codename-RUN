use crate::shared::api_error::ApiError;
use codename_run_game_rules::{FULL_STEP_PERCENT, GameRules};
use sqlx::PgConnection;

const KEEP_ALL: &str =
    "UPDATE hexes SET fades_at = now() + make_interval(days => $1) WHERE fades_at <= now()";
const KEEP_NEAR_BASES: &str = "
    UPDATE hexes SET fades_at = now() + make_interval(days => $1)
    FROM bases
    WHERE bases.player_id = hexes.owner_id AND hexes.fades_at <= now()
        AND meters_between(bases.position, hexes.center) <= $2
";
const RELEASE_WEAKEST: &str = "
    DELETE FROM hexes
    WHERE fades_at <= now() AND strength_percent <= $1
        AND NOT EXISTS (
            SELECT 1 FROM holidays
            WHERE holidays.player_id = hexes.owner_id AND NOT holidays.is_settled
        )
";
const WEAKEN: &str = "
    UPDATE hexes
    SET strength_percent = strength_percent - $1,
        fades_at = now() + make_interval(days => $2)
    WHERE fades_at <= now()
        AND NOT EXISTS (
            SELECT 1 FROM holidays
            WHERE holidays.player_id = hexes.owner_id AND NOT holidays.is_settled
        )
";

pub async fn fade(connection: &mut PgConnection, rules: &GameRules) -> Result<bool, ApiError> {
    let days = i32::try_from(rules.fading.days).map_err(ApiError::unavailable)?;
    if !rules.fading.is_on {
        sqlx::query(KEEP_ALL).bind(days).execute(connection).await?;
        return Ok(false);
    }
    sqlx::query(KEEP_NEAR_BASES)
        .bind(days)
        .bind(rules.bases.protection_meters)
        .execute(&mut *connection)
        .await?;
    let released = sqlx::query(RELEASE_WEAKEST)
        .bind(FULL_STEP_PERCENT)
        .execute(&mut *connection)
        .await?;
    let weakened = sqlx::query(WEAKEN)
        .bind(FULL_STEP_PERCENT)
        .bind(days)
        .execute(connection)
        .await?;
    Ok(released.rows_affected() + weakened.rows_affected() > 0)
}
