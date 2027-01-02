use super::api_error::ApiError;
use sqlx::{
    PgPool,
    migrate::Migrator,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::{sync::Arc, time::Duration};
use tokio::sync::OnceCell;

static MIGRATIONS: Migrator = sqlx::migrate!("db/migrations");

const MAX_CONNECTIONS: u32 = 5;
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Default)]
pub struct Database(Option<Arc<MigratedPool>>);

struct MigratedPool {
    pool: PgPool,
    is_migrated: OnceCell<()>,
}

impl Database {
    pub fn not_set_up() -> Self {
        Self::default()
    }

    pub fn from_url(url: &str) -> Result<Self, sqlx::Error> {
        let options: PgConnectOptions = url.parse()?;
        let pool = PgPoolOptions::new()
            .max_connections(MAX_CONNECTIONS)
            .acquire_timeout(CONNECTION_TIMEOUT)
            .connect_lazy_with(options);
        Ok(Self::from_pool(pool))
    }

    pub fn from_pool(pool: PgPool) -> Self {
        Self(Some(Arc::new(MigratedPool {
            pool,
            is_migrated: OnceCell::new(),
        })))
    }

    pub async fn pool(&self) -> Result<&PgPool, ApiError> {
        let Some(database) = &self.0 else {
            return Err(ApiError::unavailable("no database is set up"));
        };
        database
            .is_migrated
            .get_or_try_init(|| async { MIGRATIONS.run(&database.pool).await })
            .await
            .map_err(ApiError::unavailable)?;
        Ok(&database.pool)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEFORE_ALL_MIGRATIONS: i64 = 0;

    #[sqlx::test(migrations = false)]
    async fn migrations_can_be_undone_and_repeated(pool: PgPool) {
        MIGRATIONS.run(&pool).await.unwrap();
        MIGRATIONS.undo(&pool, BEFORE_ALL_MIGRATIONS).await.unwrap();
        MIGRATIONS.run(&pool).await.unwrap();
    }
}
