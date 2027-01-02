use crate::{
    catalog::MODES,
    color::Color,
    problem::{Problem, ProblemCode},
    settings::LiveSettings,
    texts::LANGUAGES,
};
use serde_json::Value;

const MIN_TEXT_CONTRAST: f64 = 4.5;

const TEXT_COLORS: [&str; 5] = ["text", "mutedText", "danger", "success", "warning"];
const TEXT_BACKGROUNDS: [&str; 3] = ["background", "surface", "surfaceRaised"];

const MESSAGES: [(&str, &str); 2] = [
    ("app.announcement.isShown", "app.announcement.text"),
    ("app.maintenance.isOn", "app.maintenance.text"),
];

pub fn problems(settings: &LiveSettings) -> Vec<Problem> {
    let mut problems = Vec::new();
    for mode in MODES {
        problems.extend(contrast_problems(settings, mode));
        problems.extend(trade_size_problem(settings, mode));
    }
    problems.extend(missing_message_problems(settings));
    problems
}

fn contrast_problems(settings: &LiveSettings, mode: &str) -> Vec<Problem> {
    let texts = TEXT_COLORS
        .iter()
        .flat_map(|text| TEXT_BACKGROUNDS.iter().map(move |ground| (*text, *ground)));
    texts
        .chain([("onAccent", "accent")])
        .map(|(text, ground)| (ui_key(mode, text), ui_key(mode, ground)))
        .filter(|(text, ground)| !is_readable(settings, text, ground))
        .map(|(text, ground)| Problem::between(text, ground, ProblemCode::LowContrast))
        .collect()
}

fn ui_key(mode: &str, name: &str) -> String {
    format!("theme.{mode}.ui.{name}")
}

fn is_readable(settings: &LiveSettings, text: &str, ground: &str) -> bool {
    let color = |key| settings.value(key).as_str().and_then(Color::parse);
    match (color(text), color(ground)) {
        (Some(text), Some(ground)) => text.contrast_with(ground) >= MIN_TEXT_CONTRAST,
        _ => true,
    }
}

fn trade_size_problem(settings: &LiveSettings, mode: &str) -> Option<Problem> {
    let smallest = format!("theme.{mode}.map.trade.minSize");
    let largest = format!("theme.{mode}.map.trade.maxSize");
    let is_reversed = settings.value(&smallest).as_f64() > settings.value(&largest).as_f64();
    is_reversed.then(|| Problem::between(smallest, largest, ProblemCode::MinimumAboveMaximum))
}

fn missing_message_problems(settings: &LiveSettings) -> Vec<Problem> {
    MESSAGES
        .iter()
        .filter(|(switch, text)| {
            settings.value(switch).as_bool() == Some(true)
                && !has_every_language(settings.value(text))
        })
        .map(|(switch, text)| Problem::between(*text, *switch, ProblemCode::MissingText))
        .collect()
}

fn has_every_language(texts: &Value) -> bool {
    LANGUAGES.iter().all(|language| {
        texts[*language]
            .as_str()
            .is_some_and(|text| !text.trim().is_empty())
    })
}
