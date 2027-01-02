use crate::{
    catalog::Catalog,
    cross_checks,
    problem::{Problem, ProblemCode},
    texts::{TextCatalog, TextOverrides},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

const MISSING: &Value = &Value::Null;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsDocument {
    #[serde(default)]
    pub settings: BTreeMap<String, Value>,
    #[serde(default)]
    pub texts: TextOverrides,
}

impl SettingsDocument {
    pub fn usable(&self, catalog: &Catalog, texts: &TextCatalog) -> Self {
        let mut settings = self.settings.clone();
        settings.retain(|key, value| check(catalog, key, value).is_ok());
        Self {
            settings,
            texts: texts.usable(&self.texts),
        }
    }

    pub fn without_defaults(mut self, catalog: &Catalog, texts: &TextCatalog) -> Self {
        self.settings.retain(|key, value| {
            catalog
                .setting(key)
                .is_none_or(|setting| setting.default != *value)
        });
        for (language, changed) in &mut self.texts {
            let originals = texts.by_language().get(language);
            changed.retain(|key, text| originals.and_then(|all| all.get(key)) != Some(text));
        }
        self.texts.retain(|_, changed| !changed.is_empty());
        self
    }

    pub fn problems(&self, catalog: &Catalog, texts: &TextCatalog) -> Vec<Problem> {
        let mut problems: Vec<_> = self
            .settings
            .iter()
            .filter_map(|(key, value)| {
                let code = check(catalog, key, value).err()?;
                Some(Problem::new(key, code))
            })
            .collect();
        problems.extend(cross_checks::problems(&LiveSettings::new(catalog, self)));
        problems.extend(texts.problems(&self.texts));
        problems
    }
}

fn check(catalog: &Catalog, key: &str, value: &Value) -> Result<(), ProblemCode> {
    let setting = catalog.setting(key).ok_or(ProblemCode::UnknownKey)?;
    setting.kind.check(value)
}

#[derive(Debug, Clone, PartialEq)]
pub struct LiveSettings {
    values: BTreeMap<String, Value>,
}

impl LiveSettings {
    pub fn new(catalog: &Catalog, document: &SettingsDocument) -> Self {
        let values = catalog
            .groups()
            .iter()
            .flat_map(|group| &group.settings)
            .map(|setting| {
                let value = document
                    .settings
                    .get(&setting.key)
                    .filter(|value| setting.kind.check(value).is_ok())
                    .unwrap_or(&setting.default);
                (setting.key.clone(), value.clone())
            })
            .collect();
        Self { values }
    }

    pub fn value(&self, key: &str) -> &Value {
        self.values.get(key).unwrap_or(MISSING)
    }

    pub fn is_on(&self, key: &str) -> bool {
        self.value(key) == &Value::Bool(true)
    }

    pub fn section<T: DeserializeOwned>(&self, path: &str) -> Result<T, serde_json::Error> {
        let prefix = format!("{path}.");
        let values = self
            .values
            .iter()
            .filter_map(|(key, value)| Some((key.strip_prefix(&prefix)?, value)));
        serde_json::from_value(nested(values))
    }
}

pub fn nested<'a>(values: impl Iterator<Item = (&'a str, &'a Value)>) -> Value {
    let mut root = Map::new();
    for (key, value) in values {
        insert(&mut root, key, value);
    }
    Value::Object(root)
}

fn insert(object: &mut Map<String, Value>, key: &str, value: &Value) {
    let Some((first, rest)) = key.split_once('.') else {
        object.insert(key.to_owned(), value.clone());
        return;
    };
    let child = object
        .entry(first)
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(child) = child {
        insert(child, rest, value);
    }
}
