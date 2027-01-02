use std::{collections::BTreeMap, error::Error};

const LANGUAGES: [(&str, &str); 2] = [
    ("en", include_str!("../../../../../locales/en.json")),
    ("cs", include_str!("../../../../../locales/cs.json")),
];
const PREFIX: &str = "simulator.";

pub struct Texts {
    pub language: String,
    pub by_key: BTreeMap<String, String>,
}

impl Texts {
    pub fn load(language: &str) -> Result<Self, Box<dyn Error>> {
        let (_, json) = LANGUAGES
            .iter()
            .find(|(name, _)| *name == language)
            .ok_or_else(|| format!("no texts in {language}"))?;
        let mut by_key: BTreeMap<String, String> = serde_json::from_str(json)?;
        by_key.retain(|key, _| key.starts_with(PREFIX));
        Ok(Self {
            language: language.to_owned(),
            by_key,
        })
    }

    pub fn get(&self, key: &str, values: &[(&str, &str)]) -> String {
        let text = self
            .by_key
            .get(&format!("{PREFIX}{key}"))
            .map_or(key, String::as_str);
        values.iter().fold(text.to_owned(), |text, (name, value)| {
            text.replace(&format!("{{{name}}}"), value)
        })
    }
}
