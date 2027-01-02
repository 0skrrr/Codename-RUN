#![allow(clippy::unwrap_used)]

use codename_run_simulator::features::{report::Texts, scenarios::persona_catalog};
use std::{collections::BTreeSet, fs, path::Path};

const REPORT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/report");
const USED_KEY: &str = "t(\"";

fn keys_in_report() -> BTreeSet<String> {
    fs::read_dir(Path::new(REPORT_FOLDER))
        .unwrap()
        .map(|file| fs::read_to_string(file.unwrap().path()).unwrap())
        .flat_map(|script| {
            script
                .split(USED_KEY)
                .skip(1)
                .filter_map(|rest| rest.split('"').next())
                .filter(|key| key.contains('.'))
                .map(|key| format!("simulator.{key}"))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn every_language_has_every_text_of_the_report() {
    let personas = persona_catalog().unwrap();
    let mut needed = keys_in_report();
    needed.extend(
        personas
            .keys()
            .map(|name| format!("simulator.persona.{name}")),
    );
    let languages = ["en", "cs"].map(|language| Texts::load(language).unwrap());

    for texts in &languages {
        let missing: Vec<&String> = needed
            .iter()
            .filter(|key| !texts.by_key.contains_key(*key))
            .collect();
        assert!(missing.is_empty(), "{}: {missing:?}", texts.language);
    }
    let [english, czech] = languages;
    assert!(english.by_key.keys().eq(czech.by_key.keys()));
}
