use crate::{
    catalog::Catalog,
    settings::{LiveSettings, SettingsDocument, nested},
    texts::{TextCatalog, TextOverrides},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const APP_CONFIG_PATH: &str = "/v1/app-config";
pub const WATCH_CONFIG_PATH: &str = "/v1/app-config/watch";
pub const APP_CONFIG_FORMAT_VERSION: u32 = 1;

const WATCH_COLORS: [&str; 9] = [
    "background",
    "surface",
    "text",
    "mutedText",
    "accent",
    "onAccent",
    "success",
    "warning",
    "danger",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub format_version: u32,
    pub revision: i64,
    #[serde(default)]
    pub theme: Value,
    #[serde(default)]
    pub app: Value,
    #[serde(default)]
    pub rules: Value,
    #[serde(default)]
    pub texts: TextOverrides,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchConfig {
    pub format_version: u32,
    pub revision: i64,
    pub colors: BTreeMap<String, Value>,
    pub is_watch_enabled: bool,
    pub is_recording_enabled: bool,
    pub is_uploading_enabled: bool,
    pub is_maintenance_on: bool,
    pub maintenance_text: Value,
}

impl AppConfig {
    pub fn new(
        revision: i64,
        document: &SettingsDocument,
        catalog: &Catalog,
        texts: &TextCatalog,
    ) -> Self {
        let settings = LiveSettings::new(catalog, document);
        let public_keys = catalog
            .groups()
            .iter()
            .filter(|group| !group.is_server_only)
            .flat_map(|group| &group.settings)
            .map(|setting| (setting.key.as_str(), settings.value(&setting.key)));
        let mut sections = nested(public_keys);
        let mut take = |section: &str| match sections.get_mut(section) {
            Some(values) => values.take(),
            None => json!({}),
        };
        Self {
            format_version: APP_CONFIG_FORMAT_VERSION,
            revision,
            theme: take("theme"),
            app: take("app"),
            rules: take("rules"),
            texts: texts.usable(&document.texts),
        }
    }

    pub fn built_in(catalog: &Catalog, texts: &TextCatalog) -> Self {
        Self::new(0, &SettingsDocument::default(), catalog, texts)
    }

    pub fn with_unusable_values_replaced(&self, catalog: &Catalog, texts: &TextCatalog) -> Self {
        let received = json!({ "theme": self.theme, "app": self.app, "rules": self.rules });
        let settings = catalog
            .groups()
            .iter()
            .flat_map(|group| &group.settings)
            .filter_map(|setting| {
                let pointer = format!("/{}", setting.key.replace('.', "/"));
                let value = received.pointer(&pointer)?;
                Some((setting.key.clone(), value.clone()))
            })
            .collect();
        let document = SettingsDocument {
            settings,
            texts: self.texts.clone(),
        };
        Self::new(self.revision, &document, catalog, texts)
    }
}

impl WatchConfig {
    pub fn new(revision: i64, settings: &LiveSettings) -> Self {
        let colors = WATCH_COLORS
            .iter()
            .map(|name| {
                let value = settings.value(&format!("theme.dark.ui.{name}")).clone();
                ((*name).to_owned(), value)
            })
            .collect();
        Self {
            format_version: APP_CONFIG_FORMAT_VERSION,
            revision,
            colors,
            is_watch_enabled: settings.is_on("app.switches.watchEnabled"),
            is_recording_enabled: settings.is_on("app.switches.recordingEnabled"),
            is_uploading_enabled: settings.is_on("app.switches.uploadsEnabled"),
            is_maintenance_on: settings.is_on("app.maintenance.isOn"),
            maintenance_text: settings.value("app.maintenance.text").clone(),
        }
    }
}
