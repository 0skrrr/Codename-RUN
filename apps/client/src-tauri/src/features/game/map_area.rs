use crate::shared::{
    files,
    problem::Problem,
    server::{Answer, GameServer},
    services::services,
};
use codename_run_api_contract::{MAP_AREAS_PATH, MapArea, MapAreaList, map_area_path};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::{AppHandle, ipc::Response};

const AREA_FILE: &str = "map-area.json";
const AREA_INFO_FILE: &str = "map-area-info.json";
const NO_AREA: &str = "null";

#[derive(Serialize, Deserialize)]
struct SavedArea {
    area: MapArea,
}

#[tauri::command(async)]
pub fn map_area(app: AppHandle) -> Result<Response, Problem> {
    let saved = files::read_if_exists(&services(&app)?.directory.join(AREA_FILE))?;
    Ok(Response::new(saved.unwrap_or_else(|| NO_AREA.into())))
}

#[tauri::command(async)]
pub fn refresh_map_area(app: AppHandle) -> Result<Response, Problem> {
    let services = services(&app)?;
    let changed = download_if_changed(&services.server, &services.directory)?;
    Ok(Response::new(changed.unwrap_or_else(|| NO_AREA.into())))
}

fn download_if_changed(server: &GameServer, directory: &Path) -> Result<Option<String>, Problem> {
    let list: MapAreaList = server.get(MAP_AREAS_PATH)?;
    let Some(area) = list.areas.into_iter().next() else {
        return Ok(None);
    };
    let info_path = directory.join(AREA_INFO_FILE);
    let saved = files::read_if_exists(&info_path)?
        .and_then(|text| serde_json::from_str::<SavedArea>(&text).ok());
    if saved.is_some_and(|saved| saved.area == area) {
        return Ok(None);
    }
    let Answer::Body { text: packed, .. } =
        server.get_if_changed(&map_area_path(&area.id), None)?
    else {
        return Err(Problem::Unexpected);
    };
    let info = serde_json::to_string(&SavedArea { area }).map_err(Problem::unexpected)?;
    let complete = with_packed(&info, &packed).ok_or(Problem::Unexpected)?;
    files::replace(&directory.join(AREA_FILE), &complete)?;
    files::replace(&info_path, &info)?;
    Ok(Some(complete))
}

fn with_packed(info: &str, packed: &str) -> Option<String> {
    Some(format!("{},\"packed\":{packed}}}", info.strip_suffix('}')?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::session::Session;
    use semver::Version;
    use serde_json::Value;
    use std::sync::Arc;
    use tempfile::TempDir;
    use tokio::net::TcpListener;

    #[tokio::test(flavor = "multi_thread")]
    async fn the_area_is_downloaded_once_and_kept() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let router = codename_run_api::build_router(
            &"/".parse().unwrap(),
            codename_run_api::Database::not_set_up(),
        )
        .unwrap();
        tokio::spawn(async move { axum::serve(listener, router).await });

        tokio::task::block_in_place(|| {
            let directory = TempDir::new().unwrap();
            let session = Arc::new(Session::in_directory(directory.path()));
            let server = GameServer::new(Some(&url), Version::new(0, 1, 0), session);

            let first = download_if_changed(&server, directory.path()).unwrap();
            let again = download_if_changed(&server, directory.path()).unwrap();

            let area: Value = serde_json::from_str(&first.unwrap()).unwrap();
            assert_eq!(area["area"]["id"], "zlin");
            assert!(area["packed"]["roads"].is_array());
            assert!(again.is_none());
            assert!(directory.path().join(AREA_FILE).exists());
        });
    }
}
