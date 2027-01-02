use crate::features::recordings::moved_in_time;
use codename_run_api_contract::{FinishedRun, PlayerId, RunId};
use sqlx::{AssertSqlSafe, FromRow, PgPool};
use std::{collections::BTreeMap, error::Error};

const TIME_COLUMNS: &str = "
    SELECT columns.table_name::text, columns.column_name::text, columns.data_type::text
    FROM information_schema.columns columns
    JOIN information_schema.tables tables USING (table_schema, table_name)
    WHERE columns.table_schema = 'public' AND tables.table_type = 'BASE TABLE'
        AND columns.table_name NOT LIKE 'admin%' AND columns.table_name NOT LIKE '\\_%'
        AND (columns.data_type = 'timestamp with time zone'
            OR (columns.data_type = 'bigint' AND columns.column_name LIKE '%\\_ms'))
    ORDER BY 1, 2
";
const OPEN_RECORDINGS: &str = "
    SELECT runs.player_id, runs.run_id, runs.original_recording
    FROM runs JOIN run_results USING (player_id, run_id)
    WHERE run_results.status IN ('held', 'processing')
";
const REPLACE_RECORDING: &str =
    "UPDATE runs SET original_recording = $3 WHERE player_id = $1 AND run_id = $2";
const BACKDATE_START: &str =
    "UPDATE run_starts SET issued_at = to_timestamp($2 / 1000.0) WHERE code = $1";
const TIMESTAMP_TYPE: &str = "timestamp with time zone";

#[derive(FromRow)]
struct TimeColumn {
    table_name: String,
    column_name: String,
    data_type: String,
}

#[derive(FromRow)]
struct OpenRecording {
    player_id: PlayerId,
    run_id: RunId,
    original_recording: Vec<u8>,
}

pub struct TimeMachine {
    statements: Vec<String>,
}

impl TimeMachine {
    pub async fn new(pool: &PgPool) -> Result<Self, sqlx::Error> {
        let columns: Vec<TimeColumn> = sqlx::query_as(TIME_COLUMNS).fetch_all(pool).await?;
        let mut changes: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for column in columns {
            let name = column.column_name;
            let earlier = if column.data_type == TIMESTAMP_TYPE {
                format!("\"{name}\" = \"{name}\" - make_interval(secs => $1 / 1000.0)")
            } else {
                format!("\"{name}\" = \"{name}\" - $1::bigint")
            };
            changes.entry(column.table_name).or_default().push(earlier);
        }
        Ok(Self {
            statements: changes
                .into_iter()
                .map(|(table, changes)| format!("UPDATE \"{table}\" SET {}", changes.join(", ")))
                .collect(),
        })
    }

    pub async fn skip(&self, pool: &PgPool, duration_ms: i64) -> Result<(), sqlx::Error> {
        let mut transaction = pool.begin().await?;
        for statement in &self.statements {
            sqlx::query(AssertSqlSafe(statement.clone()))
                .bind(duration_ms)
                .execute(&mut *transaction)
                .await?;
        }
        transaction.commit().await
    }
}

pub async fn move_open_recordings(pool: &PgPool, by_ms: i64) -> Result<(), Box<dyn Error>> {
    let recordings: Vec<OpenRecording> = sqlx::query_as(OPEN_RECORDINGS).fetch_all(pool).await?;
    for recording in recordings {
        let run: FinishedRun = serde_json::from_slice(&recording.original_recording)?;
        sqlx::query(REPLACE_RECORDING)
            .bind(recording.player_id)
            .bind(recording.run_id)
            .bind(serde_json::to_vec(&moved_in_time(run, by_ms))?)
            .execute(pool)
            .await?;
    }
    Ok(())
}

pub async fn backdate_start_code(
    pool: &PgPool,
    code: uuid::Uuid,
    at_ms: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(BACKDATE_START)
        .bind(code)
        .bind(at_ms)
        .execute(pool)
        .await?;
    Ok(())
}
