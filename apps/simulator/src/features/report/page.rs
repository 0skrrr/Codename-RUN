use super::{
    land::{Hexes, LandChanges, pack_land},
    texts::Texts,
};
use crate::features::{
    scenarios::Scenario,
    simulation::VariantResult,
    streets::{PackedStreets, Town},
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

const PAGE: &str = include_str!("../../../report/page.html");
const STYLE: &str = include_str!("../../../report/style.css");
const SCRIPTS: [&str; 8] = [
    include_str!("../../../report/basics.js"),
    include_str!("../../../report/summary.js"),
    include_str!("../../../report/land.js"),
    include_str!("../../../report/map.js"),
    include_str!("../../../report/charts.js"),
    include_str!("../../../report/tables.js"),
    include_str!("../../../report/comparison.js"),
    include_str!("../../../report/main.js"),
];
const PAGE_FILE: &str = "report.html";
const RESULTS_FILE: &str = "results.json";

#[derive(Serialize)]
struct Results<'a> {
    scenario: &'a Scenario,
    variants: &'a [VariantResult],
}

#[derive(Serialize)]
struct VariantView<'a> {
    #[serde(flatten)]
    result: &'a VariantResult,
    land: LandChanges,
}

#[derive(Serialize)]
struct PageData<'a> {
    language: &'a str,
    texts: &'a BTreeMap<String, String>,
    scenario: &'a Scenario,
    town: &'a PackedStreets,
    hexes: Hexes,
    variants: Vec<VariantView<'a>>,
}

pub fn write_report(
    folder: &Path,
    scenario: &Scenario,
    town: &Town,
    variants: &[VariantResult],
    texts: &Texts,
) -> Result<PathBuf, Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let results = Results { scenario, variants };
    fs::write(folder.join(RESULTS_FILE), serde_json::to_vec(&results)?)?;
    let page = folder.join(PAGE_FILE);
    fs::write(&page, render(scenario, town, variants, texts)?)?;
    Ok(page)
}

fn render(
    scenario: &Scenario,
    town: &Town,
    variants: &[VariantResult],
    texts: &Texts,
) -> Result<String, Box<dyn Error>> {
    let (hexes, land) = pack_land(variants)?;
    let data = PageData {
        language: &texts.language,
        texts: &texts.by_key,
        scenario,
        town: &town.streets,
        hexes,
        variants: variants
            .iter()
            .zip(land)
            .map(|(result, land)| VariantView { result, land })
            .collect(),
    };
    let title = texts.get("report.pageTitle", &[("scenario", &scenario.name)]);
    Ok(PAGE
        .replace("{{language}}", &texts.language)
        .replace("{{title}}", &escaped(&title))
        .replace("{{style}}", STYLE)
        .replace("{{script}}", &SCRIPTS.concat())
        .replace("{{data}}", &safe_json(&data)?))
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

fn safe_json(data: &impl Serialize) -> Result<String, serde_json::Error> {
    Ok(serde_json::to_string(data)?.replace('<', "\\u003c"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_cannot_close_its_script() {
        let json = safe_json(&["</script><script>alert(1)"]).unwrap();
        assert!(!json.contains('<'));
        let back: Vec<String> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ["</script><script>alert(1)"]);
    }
}
