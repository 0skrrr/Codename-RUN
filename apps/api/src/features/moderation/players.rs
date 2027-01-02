use crate::{
    features::{
        game,
        players::{PlayerName, name_taken, new_recovery_code, remove_player},
        scoring::{ResultRow, SignalRow},
    },
    shared::api_error::ApiError,
};
use codename_run_api_contract::{
    ErrorCode, PlayerDetail, PlayerId, PlayerOverview, PlayerRun, ResetPassword, RunId,
};
use sqlx::{FromRow, PgConnection, postgres::PgQueryResult};

pub const PLAYERS_PER_PAGE: i64 = 30;

const NEWEST_RUNS: i64 = 30;

const SEARCH_PLAYERS: &str = "
    SELECT players.id, players.number, players.name,
        (extract(epoch FROM players.created_at) * 1000)::bigint AS created_at_ms,
        (extract(epoch FROM players.suspended_at) * 1000)::bigint AS suspended_since_ms,
        (SELECT count(*) FROM hexes WHERE owner_id = players.id) AS hexes,
        (SELECT count(*) FROM run_results result
            WHERE result.player_id = players.id AND result.status = 'counted') AS counted_runs,
        (SELECT count(*) FROM run_results result
            WHERE result.player_id = players.id AND result.status = 'held') AS held_runs,
        (SELECT count(*) FROM run_results result
            WHERE result.player_id = players.id AND result.status = 'rejected') AS rejected_runs,
        (SELECT count(*) FROM player_reports report
            WHERE report.player_id = players.id AND report.closed_at IS NULL) AS open_reports
    FROM players
    WHERE ($1::uuid IS NULL OR players.id = $1)
        AND ($2 = '' OR position($2 IN players.name_key) > 0
            OR players.id::text = $2 OR players.number::text = $2)
    ORDER BY players.number DESC
    LIMIT $3 OFFSET $4
";
const READ_RUNS: &str = "
    SELECT runs.started_at_ms, runs.finished_at_ms, run_results.*
    FROM runs JOIN run_results USING (player_id, run_id)
    WHERE player_id = $1
    ORDER BY runs.started_at_ms DESC, runs.run_id DESC
    LIMIT $2
";
const SUSPEND: &str =
    "UPDATE players SET suspended_at = coalesce(suspended_at, now()) WHERE id = $1";
const RESTORE: &str = "UPDATE players SET suspended_at = NULL WHERE id = $1";
const RENAME: &str =
    "UPDATE players SET name = $2, name_key = $3 WHERE id = $1 AND name IS NOT NULL";
const HAS_ACCOUNT: &str = "SELECT name IS NOT NULL FROM players WHERE id = $1";
const REPLACE_RECOVERY_CODE: &str = "UPDATE players SET recovery_hash = $2 WHERE id = $1";

#[derive(FromRow)]
struct PlayerRow {
    id: PlayerId,
    number: i32,
    name: Option<String>,
    created_at_ms: i64,
    suspended_since_ms: Option<i64>,
    hexes: i64,
    counted_runs: i64,
    held_runs: i64,
    rejected_runs: i64,
    open_reports: i64,
}

#[derive(FromRow)]
struct RunRow {
    run_id: RunId,
    started_at_ms: i64,
    finished_at_ms: i64,
    #[sqlx(flatten)]
    result: ResultRow,
    #[sqlx(flatten)]
    suspicion: SignalRow,
}

impl From<PlayerRow> for PlayerOverview {
    fn from(row: PlayerRow) -> Self {
        Self {
            player_id: row.id,
            number: row.number,
            name: row.name,
            created_at_ms: row.created_at_ms,
            suspended_since_ms: row.suspended_since_ms,
            hexes: row.hexes,
            counted_runs: row.counted_runs,
            held_runs: row.held_runs,
            rejected_runs: row.rejected_runs,
            open_reports: row.open_reports,
        }
    }
}

pub async fn search_players(
    connection: &mut PgConnection,
    text: &str,
    offset: i64,
) -> Result<Vec<PlayerOverview>, ApiError> {
    find_players(connection, None, text, offset).await
}

pub async fn read_player(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<PlayerDetail, ApiError> {
    let player = find_players(connection, Some(player_id), "", 0)
        .await?
        .pop()
        .ok_or(ApiError(ErrorCode::PlayerNotFound))?;
    let rows: Vec<RunRow> = sqlx::query_as(READ_RUNS)
        .bind(player_id)
        .bind(NEWEST_RUNS)
        .fetch_all(connection)
        .await?;
    let newest_runs = rows
        .into_iter()
        .map(|row| {
            Ok(PlayerRun {
                run_id: row.run_id,
                started_at_ms: row.started_at_ms,
                finished_at_ms: row.finished_at_ms,
                result: row.result.try_into()?,
                signals: row.suspicion.signals.0,
            })
        })
        .collect::<Result<_, ApiError>>()?;
    Ok(PlayerDetail {
        player,
        newest_runs,
    })
}

async fn find_players(
    connection: &mut PgConnection,
    only: Option<PlayerId>,
    text: &str,
    offset: i64,
) -> Result<Vec<PlayerOverview>, ApiError> {
    let rows: Vec<PlayerRow> = sqlx::query_as(SEARCH_PLAYERS)
        .bind(only)
        .bind(text.trim().to_lowercase())
        .bind(PLAYERS_PER_PAGE)
        .bind(offset.max(0))
        .fetch_all(connection)
        .await?;
    Ok(rows.into_iter().map(PlayerOverview::from).collect())
}

pub async fn suspend_player(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<(), ApiError> {
    change_player(connection, player_id, SUSPEND).await
}

pub async fn restore_player(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<(), ApiError> {
    change_player(connection, player_id, RESTORE).await
}

async fn change_player(
    connection: &mut PgConnection,
    player_id: PlayerId,
    statement: &'static str,
) -> Result<(), ApiError> {
    game::lock(connection).await?;
    let changed = sqlx::query(statement)
        .bind(player_id)
        .execute(connection)
        .await?;
    must_exist(&changed)
}

pub async fn rename_player(
    connection: &mut PgConnection,
    player_id: PlayerId,
    name: &str,
) -> Result<(), ApiError> {
    let name = PlayerName::parse(name)?;
    game::lock(connection).await?;
    must_have_account(connection, player_id).await?;
    sqlx::query(RENAME)
        .bind(player_id)
        .bind(name.shown)
        .bind(name.key)
        .execute(&mut *connection)
        .await
        .map_err(name_taken)?;
    game::mark_changed(connection).await
}

pub async fn reset_password(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<ResetPassword, ApiError> {
    must_have_account(connection, player_id).await?;
    let (recovery_code, recovery_hash) = new_recovery_code()?;
    sqlx::query(REPLACE_RECOVERY_CODE)
        .bind(player_id)
        .bind(recovery_hash)
        .execute(connection)
        .await?;
    Ok(ResetPassword { recovery_code })
}

pub async fn delete_player(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<(), ApiError> {
    remove_player(connection, player_id).await
}

async fn must_have_account(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<(), ApiError> {
    let has_account: bool = sqlx::query_scalar(HAS_ACCOUNT)
        .bind(player_id)
        .fetch_optional(connection)
        .await?
        .ok_or(ApiError(ErrorCode::PlayerNotFound))?;
    if !has_account {
        return Err(ApiError(ErrorCode::AccountNeeded));
    }
    Ok(())
}

fn must_exist(changed: &PgQueryResult) -> Result<(), ApiError> {
    if changed.rows_affected() == 0 {
        return Err(ApiError(ErrorCode::PlayerNotFound));
    }
    Ok(())
}
