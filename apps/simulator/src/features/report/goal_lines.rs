use super::texts::Texts;
use crate::features::simulation::{GoalResult, VariantResult};
use serde_json::Value;

pub fn goal_lines(variants: &[VariantResult], texts: &Texts) -> String {
    let lines: Vec<String> = variants
        .iter()
        .flat_map(|variant| {
            variant
                .goals
                .iter()
                .map(|goal| format!("{}: {}", variant.name, goal_line(goal, texts)))
        })
        .collect();
    lines.join("\n")
}

fn goal_line(goal: &GoalResult, texts: &Texts) -> String {
    let cheat = goal
        .cheat
        .and_then(|cheat| serde_json::to_value(cheat).ok())
        .as_ref()
        .and_then(Value::as_str)
        .map(|name| texts.get(&format!("cheat.{name}"), &[]))
        .unwrap_or_default();
    let name = texts.get(&format!("goal.{}", goal.goal), &[("cheat", &cheat)]);
    let limit = if goal.is_limit {
        "goal.atMost"
    } else {
        "goal.atLeast"
    };
    let wanted = texts.get(limit, &[("value", &format!("{:.1}", goal.wanted))]);
    let state = texts.get(
        if goal.is_met {
            "goal.met"
        } else {
            "goal.missed"
        },
        &[],
    );
    format!("{name}: {:.1}, {state} ({wanted})", goal.reached)
}
