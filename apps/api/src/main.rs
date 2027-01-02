use codename_run_api::{BasePath, Database, advance_game, build_router, invite_owner};
use std::{env, error::Error, fmt::Display, net::SocketAddr, str::FromStr, time::Duration};
use tokio::{
    net::TcpListener,
    time::{MissedTickBehavior, interval},
};

const LISTEN_ADDRESS_VARIABLE: &str = "API_LISTEN_ADDRESS";
const BASE_PATH_VARIABLE: &str = "API_BASE_PATH";
const DATABASE_URL_VARIABLE: &str = "DATABASE_URL";
const INVITE_OWNER_COMMAND: &str = "invite-owner";
const GAME_STEP: Duration = Duration::from_secs(60);
const USAGE: &str = "usage: codename-run-api [invite-owner <name> <address of the admin panel>]";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => serve().await,
        [INVITE_OWNER_COMMAND, name, panel_address] => print_invite(name, panel_address).await,
        _ => Err(USAGE.into()),
    }
}

async fn print_invite(name: &str, panel_address: &str) -> Result<(), Box<dyn Error>> {
    let token = invite_owner(&database_from_environment()?, name).await?;
    println!("{}/#invite={token}", panel_address.trim_end_matches('/'));
    Ok(())
}

async fn serve() -> Result<(), Box<dyn Error>> {
    let address: SocketAddr = required(LISTEN_ADDRESS_VARIABLE)?;
    let base_path: BasePath = required(BASE_PATH_VARIABLE)?;
    let database = database_from_environment()?;
    let listener = TcpListener::bind(address).await?;
    tokio::spawn(run_game(database.clone()));
    axum::serve(listener, build_router(&base_path, database)?)
        .with_graceful_shutdown(shutdown_requested())
        .await?;
    Ok(())
}

fn database_from_environment() -> Result<Database, String> {
    match env::var(DATABASE_URL_VARIABLE) {
        Ok(url) if !url.is_empty() => {
            Database::from_url(&url).map_err(|_| format!("{DATABASE_URL_VARIABLE} is not valid"))
        }
        _ => Ok(Database::not_set_up()),
    }
}

async fn run_game(database: Database) {
    if database.pool().await.is_ok() {
        eprintln!("Storage is ready");
    }
    let mut clock = interval(GAME_STEP);
    clock.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        clock.tick().await;
        if let Err(problem) = advance_game(&database).await {
            eprintln!("{problem}");
        }
    }
}

fn required<T>(variable: &str) -> Result<T, String>
where
    T: FromStr,
    T::Err: Display,
{
    env::var(variable)
        .map_err(|error| format!("{variable}: {error}"))?
        .parse()
        .map_err(|error| format!("{variable}: {error}"))
}

#[cfg(unix)]
async fn shutdown_requested() {
    use tokio::signal::unix::{SignalKind, signal};

    if let Ok(mut terminate) = signal(SignalKind::terminate()) {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        }
    }
}

#[cfg(not(unix))]
async fn shutdown_requested() {
    let _ = tokio::signal::ctrl_c().await;
}
