use super::{
    personas::Persona,
    scenario::{Scenario, Variant},
};
use serde_json::{Map, Value};
use std::{collections::BTreeMap, error::Error, fs, path::Path};

const PERSONAS: &str = include_str!("../../../scenarios/personas.json");
const DEFAULTS: &str = include_str!("../../../scenarios/defaults.json");
const BUILT_IN: [(&str, &str); 7] = [
    ("smoke", include_str!("../../../scenarios/smoke.json")),
    ("town", include_str!("../../../scenarios/town.json")),
    ("cheaters", include_str!("../../../scenarios/cheaters.json")),
    ("honest", include_str!("../../../scenarios/honest.json")),
    ("takeover", include_str!("../../../scenarios/takeover.json")),
    ("trade", include_str!("../../../scenarios/trade.json")),
    ("rush", include_str!("../../../scenarios/rush.json")),
];
const BASED_ON: &str = "basedOn";
const ONLY_VARIANT: &str = "current";

type Object = Map<String, Value>;
type Catalog = BTreeMap<String, Object>;

#[derive(Debug, Clone, Default)]
pub struct Changes {
    pub options: Vec<(String, Value)>,
    pub settings: Vec<(String, Value)>,
    pub players: Option<u32>,
    pub cheaters_percent: Option<f64>,
}

pub fn built_in_scenarios() -> Result<Vec<(String, String)>, Box<dyn Error>> {
    BUILT_IN
        .iter()
        .map(|(name, text)| {
            let content: Value = serde_json::from_str(text)?;
            let description = content["description"].as_str().unwrap_or_default();
            Ok(((*name).to_owned(), description.to_owned()))
        })
        .collect()
}

pub fn persona_catalog() -> Result<Catalog, serde_json::Error> {
    serde_json::from_str(PERSONAS)
}

pub fn load(name_or_path: &str, changes: &Changes) -> Result<Scenario, Box<dyn Error>> {
    let text = match BUILT_IN.iter().find(|(name, _)| *name == name_or_path) {
        Some((_, text)) => (*text).to_owned(),
        None => fs::read_to_string(Path::new(name_or_path))
            .map_err(|error| format!("no scenario called {name_or_path}: {error}"))?,
    };
    from_text(&text, changes)
}

fn from_text(text: &str, changes: &Changes) -> Result<Scenario, Box<dyn Error>> {
    let mut content: Value = serde_json::from_str(DEFAULTS)?;
    merge(&mut content, serde_json::from_str(text)?);
    for (path, value) in &changes.options {
        set_option(&mut content, path, value.clone())?;
    }
    let mut scenario: Scenario = serde_json::from_value(content)?;
    scenario.settings.extend(changes.settings.iter().cloned());
    resolve_personas(&mut scenario)?;
    if let Some(percent) = changes.cheaters_percent {
        set_cheaters(&mut scenario, percent);
    }
    if let Some(players) = changes.players {
        scale_to(&mut scenario, players);
    }
    if scenario.variants.is_empty() {
        scenario.variants.push(Variant {
            name: ONLY_VARIANT.to_owned(),
            settings: BTreeMap::new(),
        });
    }
    check(&scenario)?;
    Ok(scenario)
}

fn merge(base: &mut Value, changes: Value) {
    match (base, changes) {
        (Value::Object(base), Value::Object(changes)) => {
            for (key, value) in changes {
                merge(base.entry(key).or_insert(Value::Null), value);
            }
        }
        (base, changes) => *base = changes,
    }
}

fn set_option(content: &mut Value, path: &str, value: Value) -> Result<(), String> {
    let pointer = format!("/{}", path.replace('.', "/"));
    if let Some(place) = content.pointer_mut(&pointer) {
        *place = value;
        return Ok(());
    }
    let (parent, name) = pointer.rsplit_once('/').unwrap_or(("", &pointer));
    content
        .pointer_mut(parent)
        .and_then(Value::as_object_mut)
        .map(|parent| parent.insert(name.to_owned(), value))
        .map(|_| ())
        .ok_or_else(|| format!("there is no option {path}"))
}

fn resolve_personas(scenario: &mut Scenario) -> Result<(), Box<dyn Error>> {
    let mut catalog = persona_catalog()?;
    for (name, changes) in scenario.personas.clone() {
        let based_on = changes.get(BASED_ON).and_then(Value::as_str);
        let base = based_on.and_then(|base| catalog.get(base));
        let persona = base.cloned().unwrap_or_default();
        let own = changes.into_iter().filter(|(key, _)| key != BASED_ON);
        catalog.insert(name, persona.into_iter().chain(own).collect());
    }
    for group in &mut scenario.population {
        let base = catalog
            .get(&group.persona)
            .ok_or_else(|| format!("no persona called {}", group.persona))?;
        let all: Object = base
            .clone()
            .into_iter()
            .chain(group.changes.clone())
            .collect();
        let persona: Persona = serde_json::from_value(Value::Object(all))
            .map_err(|error| format!("persona {}: {error}", group.persona))?;
        group.resolved = Some(persona);
    }
    Ok(())
}

fn is_cheating(scenario: &Scenario, index: usize) -> bool {
    scenario.population[index]
        .resolved
        .as_ref()
        .is_some_and(|persona| !persona.cheats.is_empty())
}

fn set_cheaters(scenario: &mut Scenario, percent: f64) {
    let total: u32 = scenario.population.iter().map(|group| group.count).sum();
    let cheaters = (f64::from(total) * percent / 100.0).round() as u32;
    let (cheating, honest): (Vec<usize>, Vec<usize>) =
        (0..scenario.population.len()).partition(|index| is_cheating(scenario, *index));
    share_out(scenario, &cheating, cheaters);
    share_out(scenario, &honest, total - cheaters.min(total));
}

fn scale_to(scenario: &mut Scenario, players: u32) {
    let all: Vec<usize> = (0..scenario.population.len()).collect();
    share_out(scenario, &all, players);
}

fn share_out(scenario: &mut Scenario, groups: &[usize], players: u32) {
    let before: u32 = groups
        .iter()
        .map(|index| scenario.population[*index].count)
        .sum();
    let (mut seen, mut given) = (0, 0);
    for index in groups {
        let group = &mut scenario.population[*index];
        seen += group.count;
        let due = f64::from(players) * f64::from(seen) / f64::from(before.max(1));
        group.count = due.round() as u32 - given;
        given += group.count;
    }
}

fn check(scenario: &Scenario) -> Result<(), String> {
    let players: u32 = scenario.population.iter().map(|group| group.count).sum();
    let is_range = |range: [f64; 2]| range[0] >= 0.0 && range[0] <= range[1];
    let has_good_personas = scenario
        .population
        .iter()
        .filter_map(|group| group.resolved.as_ref())
        .all(|persona| {
            is_range(persona.distance_km)
                && is_range(persona.kmh)
                && is_range(persona.upload_delay_hours)
                && persona.distance_km[0] > 0.0
                && persona.kmh[0] > 0.0
        });
    let checks = [
        (players > 0, "the scenario has no players"),
        (scenario.days > 0, "the scenario needs at least one day"),
        (scenario.concurrency > 0, "concurrency must be at least 1"),
        (
            (1.0..=15.0).contains(&scenario.sample_seconds),
            "sampleSeconds must be between 1 and 15",
        ),
        (
            is_range(scenario.network.delay_ms),
            "network.delayMs must be two rising numbers",
        ),
        (
            has_good_personas,
            "a persona has a distance, speed or delay that is not two rising numbers",
        ),
    ];
    checks
        .into_iter()
        .find(|(is_fine, _)| !is_fine)
        .map_or(Ok(()), |(_, problem)| Err(problem.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn players(scenario: &Scenario) -> u32 {
        scenario.population.iter().map(|group| group.count).sum()
    }

    #[test]
    fn every_built_in_scenario_loads() {
        for (name, _) in BUILT_IN {
            load(name, &Changes::default()).unwrap_or_else(|error| panic!("{name}: {error}"));
        }
    }

    #[test]
    fn scales_players_and_cheaters_exactly() {
        let changes = Changes {
            players: Some(77),
            cheaters_percent: Some(30.0),
            ..Changes::default()
        };
        let scenario = load("town", &changes).unwrap();
        let cheaters: u32 = (0..scenario.population.len())
            .filter(|index| is_cheating(&scenario, *index))
            .map(|index| scenario.population[index].count)
            .sum();

        assert_eq!(players(&scenario), 77);
        assert!((21..=25).contains(&cheaters), "{cheaters}");
    }

    #[test]
    fn options_change_one_value_deep_inside() {
        let changes = Changes {
            options: vec![("network.lostAnswerPercent".to_owned(), json!(42))],
            ..Changes::default()
        };
        let scenario = load("smoke", &changes).unwrap();

        assert_eq!(scenario.network.lost_answer_percent, 42.0);
    }

    #[test]
    fn refuses_misspelled_options() {
        let changes = Changes {
            options: vec![("network.lostAnswers".to_owned(), json!(42))],
            ..Changes::default()
        };

        assert!(load("smoke", &changes).is_err());
    }

    #[test]
    fn a_persona_can_be_based_on_another() {
        let text = json!({
            "personas": {"jogger": {"basedOn": "casual", "runsPerWeek": 7}},
            "population": [{"persona": "jogger", "count": 2, "changes": {"usualHour": 6}}]
        });
        let scenario = from_text(&text.to_string(), &Changes::default()).unwrap();
        let persona = scenario.population[0].resolved.clone().unwrap();

        assert_eq!((persona.runs_per_week, persona.usual_hour), (7.0, 6.0));
    }
}
