use sqlx::{
    AssertSqlSafe, ConnectOptions, Connection, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::error::Error;
use uuid::Uuid;

const NAME_PREFIX: &str = "codename_run_simulation_";
const SERVER_CONNECTIONS: u32 = 5;
const OWN_CONNECTIONS: u32 = 2;

pub struct ThrowawayDatabase {
    name: String,
    options: PgConnectOptions,
    pool: PgPool,
    server_pool: PgPool,
}

impl ThrowawayDatabase {
    pub async fn create(url: &str) -> Result<Self, Box<dyn Error>> {
        let options: PgConnectOptions = url.parse()?;
        let name = format!("{NAME_PREFIX}{}", Uuid::new_v4().simple());
        run_on_server(&options, format!("CREATE DATABASE {name}")).await?;
        let own = options
            .clone()
            .database(&name)
            .options([("synchronous_commit", "off")]);
        let pool_of = |connections| {
            PgPoolOptions::new()
                .max_connections(connections)
                .connect_lazy_with(own.clone())
        };
        Ok(Self {
            pool: pool_of(OWN_CONNECTIONS),
            server_pool: pool_of(SERVER_CONNECTIONS),
            name,
            options,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub fn server_pool(&self) -> PgPool {
        self.server_pool.clone()
    }

    pub async fn remove(self) -> Result<(), Box<dyn Error>> {
        self.pool.close().await;
        self.server_pool.close().await;
        let statement = format!("DROP DATABASE {} WITH (FORCE)", self.name);
        run_on_server(&self.options, statement).await
    }
}

async fn run_on_server(
    options: &PgConnectOptions,
    statement: String,
) -> Result<(), Box<dyn Error>> {
    let mut connection = options.connect().await?;
    sqlx::query(AssertSqlSafe(statement))
        .execute(&mut connection)
        .await?;
    connection.close().await?;
    Ok(())
}
