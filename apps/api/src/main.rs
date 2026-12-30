use std::{env, error::Error, net::SocketAddr};
use tokio::net::TcpListener;

const LISTEN_ADDRESS_VARIABLE: &str = "API_LISTEN_ADDRESS";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let address = listen_address()?;
    let listener = TcpListener::bind(address).await?;
    axum::serve(listener, codename_run_api::build_router()?)
        .with_graceful_shutdown(shutdown_requested())
        .await?;
    Ok(())
}

fn listen_address() -> Result<SocketAddr, String> {
    env::var(LISTEN_ADDRESS_VARIABLE)
        .map_err(|error| format!("{LISTEN_ADDRESS_VARIABLE}: {error}"))?
        .parse()
        .map_err(|error| format!("{LISTEN_ADDRESS_VARIABLE}: {error}"))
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
