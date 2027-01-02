mod admin_desk;
mod logbook;
mod server;
mod throwaway_database;
mod time_travel;
mod web_client;

pub use admin_desk::{AdminDesk, HeldRunKey};
pub use logbook::{Logbook, Problem, ProblemKind, Speed};
pub use throwaway_database::ThrowawayDatabase;
pub use time_travel::backdate_start_code;
pub use web_client::{Call, Refusal, WebClient};

use crate::shared::geo::{MS_PER_DAY, MS_PER_HOUR};
use codename_run_api::{Database, advance_game};
use server::RunningServer;
use std::{error::Error, sync::Arc};
use time_travel::TimeMachine;

const HOURS_PER_STEP: i64 = 12;

pub struct World {
    pub web: WebClient,
    pub admin: AdminDesk,
    pub log: Arc<Logbook>,
    pub database: ThrowawayDatabase,
    game: Database,
    time_machine: TimeMachine,
    server: RunningServer,
}

impl World {
    pub async fn open(database_url: &str, delay_ms: [f64; 2]) -> Result<Self, Box<dyn Error>> {
        let database = ThrowawayDatabase::create(database_url).await?;
        let game = Database::from_pool(database.server_pool());
        advance_game(&game).await?;
        let server = RunningServer::start(game.clone()).await?;
        let log = Arc::new(Logbook::default());
        let web = WebClient::new(server.address(), log.clone(), delay_ms)?;
        Ok(Self {
            admin: AdminDesk::open(&game, web.clone()).await?,
            time_machine: TimeMachine::new(database.pool()).await?,
            web,
            log,
            database,
            game,
            server,
        })
    }

    pub async fn let_a_day_pass(&self) -> Result<(), Box<dyn Error>> {
        let pool = self.database.pool();
        time_travel::move_open_recordings(pool, -MS_PER_DAY).await?;
        for _ in 0..MS_PER_DAY / (HOURS_PER_STEP * MS_PER_HOUR) {
            self.time_machine
                .skip(pool, HOURS_PER_STEP * MS_PER_HOUR)
                .await?;
            advance_game(&self.game).await?;
        }
        Ok(())
    }

    pub async fn close(self, is_kept: bool) -> Result<(), Box<dyn Error>> {
        self.server.stop();
        drop(self.game);
        if is_kept {
            eprintln!("Kept the database {}", self.database.name());
            return Ok(());
        }
        self.database.remove().await
    }
}
