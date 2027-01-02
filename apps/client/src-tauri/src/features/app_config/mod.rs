use crate::shared::{
    last_known::LastKnown, problem::Problem, server::GameServer, services::services,
};
use codename_run_live_settings::{
    APP_CONFIG_FORMAT_VERSION, APP_CONFIG_PATH, AppConfig, Catalog, TextCatalog,
};
use tauri::AppHandle;

pub const SAVED_NAME: &str = "app-config";

#[tauri::command(async)]
pub fn app_config(app: AppHandle) -> Result<AppConfig, Problem> {
    let parts = Parts::load()?;
    Ok(match services(&app) {
        Ok(services) => parts.saved(&services.last_known),
        Err(_) => parts.built_in(),
    })
}

#[tauri::command(async)]
pub fn refresh_app_config(app: AppHandle) -> Result<AppConfig, Problem> {
    let services = services(&app)?;
    Parts::load()?.refresh(&services.server, &services.last_known)
}

struct Parts {
    catalog: Catalog,
    texts: TextCatalog,
}

impl Parts {
    fn load() -> Result<Self, Problem> {
        Ok(Self {
            catalog: Catalog::built_in().map_err(Problem::unexpected)?,
            texts: TextCatalog::built_in().map_err(Problem::unexpected)?,
        })
    }

    fn built_in(&self) -> AppConfig {
        AppConfig::built_in(&self.catalog, &self.texts)
    }

    fn saved(&self, last_known: &LastKnown) -> AppConfig {
        last_known
            .saved::<AppConfig>(SAVED_NAME)
            .ok()
            .flatten()
            .map_or_else(|| self.built_in(), |config| self.usable(&config))
    }

    fn refresh(&self, server: &GameServer, last_known: &LastKnown) -> Result<AppConfig, Problem> {
        let config = last_known
            .fetch_if::<AppConfig>(server, SAVED_NAME, APP_CONFIG_PATH, |config| {
                config.format_version <= APP_CONFIG_FORMAT_VERSION
            })?
            .value;
        Ok(self.usable(&config))
    }

    fn usable(&self, config: &AppConfig) -> AppConfig {
        config.with_unusable_values_replaced(&self.catalog, &self.texts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::session::Session;
    use axum::{Json, Router, routing::get};
    use semver::Version;
    use serde_json::{Value, json};
    use std::sync::Arc;
    use tempfile::TempDir;
    use tokio::net::TcpListener;

    async fn refreshed(answer: Value) -> (Result<AppConfig, Problem>, AppConfig) {
        let router = Router::new().route(APP_CONFIG_PATH, get(|| async { Json(answer) }));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await });
        tokio::task::block_in_place(|| {
            let directory = TempDir::new().unwrap();
            let session = Arc::new(Session::in_directory(directory.path()));
            let server = GameServer::new(Some(&url), Version::new(0, 1, 0), session);
            let last_known = LastKnown::open(directory.path()).unwrap();
            let parts = Parts::load().unwrap();
            let result = parts.refresh(&server, &last_known);
            (result, parts.saved(&last_known))
        })
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_new_look_is_used_and_remembered_and_broken_values_are_replaced() {
        let (refreshed, saved) = refreshed(json!({
            "formatVersion": 1,
            "revision": 7,
            "theme": { "light": { "ui": { "accent": "#123456", "text": "red" } } },
        }))
        .await;

        let refreshed = refreshed.unwrap();
        let built_in = Parts::load().unwrap().built_in();
        assert_eq!(refreshed.theme["light"]["ui"]["accent"], "#123456");
        assert_eq!(
            refreshed.theme["light"]["ui"]["text"],
            built_in.theme["light"]["ui"]["text"]
        );
        assert_eq!(saved, refreshed);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn an_answer_in_a_newer_format_changes_nothing() {
        let (refreshed, saved) = refreshed(json!({ "formatVersion": 2, "revision": 8 })).await;

        assert_eq!(refreshed.unwrap_err(), Problem::Unexpected);
        assert_eq!(saved, Parts::load().unwrap().built_in());
    }
}
