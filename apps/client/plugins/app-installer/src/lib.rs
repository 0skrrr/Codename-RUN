#![cfg(target_os = "android")]

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{
    AppHandle, Manager, Runtime,
    plugin::{PluginHandle, TauriPlugin, mobile::PluginInvokeError},
};

const PLUGIN_NAME: &str = "app-installer";
const PLUGIN_PACKAGE: &str = "cz.codenamerun.installer";
const PLUGIN_CLASS: &str = "AppInstallerPlugin";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallRequest<'a> {
    file_name: &'a str,
}

#[derive(Deserialize)]
struct DownloadDirectory {
    path: PathBuf,
}

pub struct AppInstaller<R: Runtime>(PluginHandle<R>);

pub trait AppInstallerExt<R: Runtime> {
    fn app_installer(&self) -> &AppInstaller<R>;
}

impl<R: Runtime> AppInstallerExt<R> for AppHandle<R> {
    fn app_installer(&self) -> &AppInstaller<R> {
        self.state::<AppInstaller<R>>().inner()
    }
}

impl<R: Runtime> AppInstaller<R> {
    pub fn download_directory(&self) -> Result<PathBuf, PluginInvokeError> {
        let directory: DownloadDirectory = self.0.run_mobile_plugin("downloadDirectory", ())?;
        Ok(directory.path)
    }

    pub fn install(&self, apk: &Path) -> Result<(), PluginInvokeError> {
        let file_name = apk
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        self.0
            .run_mobile_plugin("install", InstallRequest { file_name })
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new(PLUGIN_NAME)
        .setup(|app, api| {
            let handle = api.register_android_plugin(PLUGIN_PACKAGE, PLUGIN_CLASS)?;
            app.manage(AppInstaller(handle));
            Ok(())
        })
        .build()
}
