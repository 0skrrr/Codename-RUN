use codename_run_api::{BasePath, build_router};
use std::{env, error::Error, fmt::Display, net::SocketAddr, str::FromStr};
use tokio::net::TcpListener;

const LISTEN_ADDRESS_VARIABLE: &str = "API_LISTEN_ADDRESS";
const BASE_PATH_VARIABLE: &str = "API_BASE_PATH";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let address: SocketAddr = required(LISTEN_ADDRESS_VARIABLE)?;
    let base_path: BasePath = required(BASE_PATH_VARIABLE)?;
    let listener = TcpListener::bind(address).await?;
    axum::serve(listener, build_router(&base_path)?)
        .with_graceful_shutdown(shutdown_requested())
        .await?;
    Ok(())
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
