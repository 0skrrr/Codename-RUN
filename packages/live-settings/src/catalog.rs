use crate::value_kind::ValueKind;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, fmt};

const THEME_JSON: &str = include_str!("../catalog/theme.json");
const APP_JSON: &str = include_str!("../catalog/app.json");
const RULES_JSON: &str = include_str!("../catalog/rules.json");

pub const MODES: [&str; 2] = ["light", "dark"];
const MODE_PLACEHOLDER: &str = "{mode}";

#[derive(Debug)]
pub enum CatalogError {
    InvalidJson(serde_json::Error),
    InvalidDefault(String),
    DuplicateKey(String),
}

impl fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(error) => {
                write!(formatter, "the settings catalog is not valid: {error}")
            }
            Self::InvalidDefault(key) => write!(formatter, "the default of {key} is not valid"),
            Self::DuplicateKey(key) => write!(formatter, "{key} is in the catalog twice"),
        }
    }
}

impl std::error::Error for CatalogError {}

impl From<serde_json::Error> for CatalogError {
    fn from(error: serde_json::Error) -> Self {
        Self::InvalidJson(error)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingGroup {
    pub id: String,
    #[serde(default)]
    pub is_server_only: bool,
    pub settings: Vec<Setting>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
    #[serde(rename(deserialize = "name", serialize = "key"))]
    pub key: String,
    #[serde(flatten)]
    pub kind: ValueKind,
    pub default: Value,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogFile {
    groups: Vec<SettingGroup>,
}

#[derive(Debug)]
pub struct Catalog {
    groups: Vec<SettingGroup>,
    positions: BTreeMap<String, (usize, usize)>,
}

impl Catalog {
    pub fn built_in() -> Result<Self, CatalogError> {
        let mut groups = Vec::new();
        for json in [THEME_JSON, APP_JSON, RULES_JSON] {
            groups.extend(serde_json::from_str::<CatalogFile>(json)?.groups);
        }
        Self::new(groups)
    }

    fn new(groups: Vec<SettingGroup>) -> Result<Self, CatalogError> {
        let groups: Vec<_> = groups.into_iter().flat_map(expand_modes).collect();
        let mut positions = BTreeMap::new();
        for (group_index, group) in groups.iter().enumerate() {
            for (setting_index, setting) in group.settings.iter().enumerate() {
                if setting.kind.check(&setting.default).is_err() {
                    return Err(CatalogError::InvalidDefault(setting.key.clone()));
                }
                let position = (group_index, setting_index);
                if positions.insert(setting.key.clone(), position).is_some() {
                    return Err(CatalogError::DuplicateKey(setting.key.clone()));
                }
            }
        }
        Ok(Self { groups, positions })
    }

    pub fn groups(&self) -> &[SettingGroup] {
        &self.groups
    }

    pub fn setting(&self, key: &str) -> Option<&Setting> {
        let (group, setting) = self.positions.get(key)?;
        self.groups.get(*group)?.settings.get(*setting)
    }
}

fn expand_modes(group: SettingGroup) -> Vec<SettingGroup> {
    if !group.id.contains(MODE_PLACEHOLDER) {
        let id = group.id.clone();
        return vec![with_full_keys(group, id, |default| default)];
    }
    MODES
        .iter()
        .map(|mode| {
            let id = group.id.replace(MODE_PLACEHOLDER, mode);
            with_full_keys(group.clone(), id, |mut default| default[*mode].take())
        })
        .collect()
}

fn with_full_keys(
    group: SettingGroup,
    id: String,
    pick_default: impl Fn(Value) -> Value,
) -> SettingGroup {
    let settings = group
        .settings
        .into_iter()
        .map(|setting| Setting {
            key: format!("{id}.{}", setting.key),
            kind: setting.kind,
            default: pick_default(setting.default),
        })
        .collect();
    SettingGroup {
        id,
        settings,
        is_server_only: group.is_server_only,
    }
}
