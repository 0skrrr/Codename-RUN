use super::{
    last_known::LastKnown,
    private_directory::private_directory,
    problem::Problem,
    server::{GameServer, configured_url},
    session::Session,
};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};
use tauri::{AppHandle, Manager};

pub struct Services {
    pub server: GameServer,
    pub last_known: LastKnown,
    pub directory: PathBuf,
}

#[derive(Default)]
pub struct ServicesState(Mutex<Option<Arc<Services>>>);

pub fn services(app: &AppHandle) -> Result<Arc<Services>, Problem> {
    let state = app.state::<ServicesState>();
    let mut slot = state.0.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(services) = slot.as_ref() {
        return Ok(services.clone());
    }
    let directory = private_directory(app)?;
    fs::create_dir_all(&directory)?;
    let services = Arc::new(Services {
        server: GameServer::new(
            configured_url(),
            app.package_info().version.clone(),
            Arc::new(Session::in_directory(&directory)),
        ),
        last_known: LastKnown::open(&directory)?,
        directory,
    });
    *slot = Some(services.clone());
    Ok(services)
}
