use crate::{
    problem::{Problem, ProblemCode},
    value_kind::check_text,
};
use std::collections::{BTreeMap, BTreeSet};

pub const LANGUAGES: [&str; 2] = ["en", "cs"];

const ENGLISH_JSON: &str = include_str!("../../../locales/en.json");
const CZECH_JSON: &str = include_str!("../../../locales/cs.json");
const KEY_PREFIXES_OUTSIDE_THE_APP: [&str; 4] = ["mapViewer.", "lab.", "admin.", "simulator."];
const MAX_TEXT_LENGTH: usize = 400;

pub type TextOverrides = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Debug)]
pub struct TextCatalog {
    by_language: TextOverrides,
}

impl TextCatalog {
    pub fn built_in() -> Result<Self, serde_json::Error> {
        let mut by_language = BTreeMap::new();
        for (language, json) in LANGUAGES.into_iter().zip([ENGLISH_JSON, CZECH_JSON]) {
            let mut texts: BTreeMap<String, String> = serde_json::from_str(json)?;
            texts.retain(|key, _| is_shown_in_the_app(key));
            by_language.insert(language.to_owned(), texts);
        }
        Ok(Self { by_language })
    }

    pub fn by_language(&self) -> &TextOverrides {
        &self.by_language
    }

    pub fn problems(&self, overrides: &TextOverrides) -> Vec<Problem> {
        each_text(overrides)
            .filter_map(|(language, key, text)| {
                let code = self.check(language, key, text).err()?;
                Some(Problem::new(format!("{language}:{key}"), code))
            })
            .collect()
    }

    pub fn usable(&self, overrides: &TextOverrides) -> TextOverrides {
        let mut usable = TextOverrides::new();
        for (language, key, text) in each_text(overrides) {
            if self.check(language, key, text).is_ok() {
                usable
                    .entry(language.to_owned())
                    .or_default()
                    .insert(key.to_owned(), text.to_owned());
            }
        }
        usable
    }

    fn check(&self, language: &str, key: &str, text: &str) -> Result<(), ProblemCode> {
        let original = self
            .by_language
            .get(language)
            .and_then(|texts| texts.get(key))
            .ok_or(ProblemCode::UnknownKey)?;
        check_text(text, 1, MAX_TEXT_LENGTH)?;
        if placeholders(text) != placeholders(original) {
            return Err(ProblemCode::PlaceholdersDiffer);
        }
        Ok(())
    }
}

fn is_shown_in_the_app(key: &str) -> bool {
    !KEY_PREFIXES_OUTSIDE_THE_APP
        .iter()
        .any(|prefix| key.starts_with(prefix))
}

fn each_text(overrides: &TextOverrides) -> impl Iterator<Item = (&str, &str, &str)> {
    overrides.iter().flat_map(|(language, texts)| {
        texts
            .iter()
            .map(move |(key, text)| (language.as_str(), key.as_str(), text.as_str()))
    })
}

fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}'))
        .map(|(name, _)| name)
        .collect()
}
