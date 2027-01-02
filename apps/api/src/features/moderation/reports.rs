use crate::shared::{api_error::ApiError, text_codes::from_text};
use codename_run_api_contract::{ErrorCode, PlayerId, PlayerReport};
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

pub const REPORTS_PER_PAGE: i64 = 30;

const LIST_OPEN: &str = "
    SELECT report.id, report.player_id, report.reporter_id, report.reason,
        players.name AS player_name,
        (extract(epoch FROM report.reported_at) * 1000)::bigint AS reported_at_ms
    FROM player_reports report JOIN players ON players.id = report.player_id
    WHERE report.closed_at IS NULL
    ORDER BY report.reported_at, report.id
    LIMIT $1 OFFSET $2
";
const CLOSE: &str = "
    UPDATE player_reports SET closed_at = now() WHERE id = $1 AND closed_at IS NULL
";

#[derive(FromRow)]
struct ReportRow {
    id: Uuid,
    player_id: PlayerId,
    player_name: Option<String>,
    reporter_id: PlayerId,
    reason: String,
    reported_at_ms: i64,
}

pub async fn list_reports(
    connection: &mut PgConnection,
    offset: i64,
) -> Result<Vec<PlayerReport>, ApiError> {
    let rows: Vec<ReportRow> = sqlx::query_as(LIST_OPEN)
        .bind(REPORTS_PER_PAGE)
        .bind(offset.max(0))
        .fetch_all(connection)
        .await?;
    rows.into_iter()
        .map(|row| {
            Ok(PlayerReport {
                report_id: row.id,
                player_id: row.player_id,
                player_name: row.player_name,
                reporter_id: row.reporter_id,
                reason: from_text(row.reason)?,
                reported_at_ms: row.reported_at_ms,
            })
        })
        .collect()
}

pub async fn close_report(connection: &mut PgConnection, report_id: Uuid) -> Result<(), ApiError> {
    let closed = sqlx::query(CLOSE)
        .bind(report_id)
        .execute(connection)
        .await?;
    if closed.rows_affected() == 0 {
        return Err(ApiError(ErrorCode::AlreadyDecided));
    }
    Ok(())
}
