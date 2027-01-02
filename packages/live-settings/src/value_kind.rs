use crate::{color::Color, problem::ProblemCode, texts::LANGUAGES};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ValueKind {
    Toggle,
    Integer {
        min: i64,
        max: i64,
        step: i64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    Number {
        min: f64,
        max: f64,
        step: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    Choice {
        options: Vec<String>,
    },
    Color,
    ColorList {
        min_items: usize,
        max_items: usize,
    },
    Text {
        min_length: usize,
        max_length: usize,
    },
    LocalizedText {
        max_length: usize,
    },
    OptionalTime,
}

impl ValueKind {
    pub fn check(&self, value: &Value) -> Result<(), ProblemCode> {
        match self {
            Self::Toggle => value.as_bool().map(drop).ok_or(ProblemCode::WrongType),
            Self::Integer { min, max, .. } => {
                let number = value.as_i64().ok_or(ProblemCode::WrongType)?;
                is_ok((*min..=*max).contains(&number), ProblemCode::OutOfRange)
            }
            Self::Number { min, max, .. } => {
                let number = value.as_f64().ok_or(ProblemCode::WrongType)?;
                is_ok((*min..=*max).contains(&number), ProblemCode::OutOfRange)
            }
            Self::Choice { options } => {
                let choice = as_text(value)?;
                is_ok(
                    options.iter().any(|option| option == choice),
                    ProblemCode::NotAnOption,
                )
            }
            Self::Color => check_color(value),
            Self::ColorList {
                min_items,
                max_items,
            } => check_color_list(value, *min_items, *max_items),
            Self::Text {
                min_length,
                max_length,
            } => check_text(as_text(value)?, *min_length, *max_length),
            Self::LocalizedText { max_length } => {
                check_localized_text(value.as_object(), *max_length)
            }
            Self::OptionalTime => {
                let is_time = value.is_null() || value.as_i64().is_some_and(|time| time >= 0);
                is_ok(is_time, ProblemCode::WrongType)
            }
        }
    }
}

pub fn check_text(text: &str, min_length: usize, max_length: usize) -> Result<(), ProblemCode> {
    if text.chars().any(char::is_control) {
        return Err(ProblemCode::InvalidCharacters);
    }
    let length = text.trim().chars().count();
    let is_allowed = length >= min_length && text.chars().count() <= max_length;
    is_ok(is_allowed, ProblemCode::WrongLength)
}

fn check_color(value: &Value) -> Result<(), ProblemCode> {
    Color::parse(as_text(value)?)
        .map(drop)
        .ok_or(ProblemCode::InvalidColor)
}

fn check_color_list(value: &Value, min_items: usize, max_items: usize) -> Result<(), ProblemCode> {
    let colors = value.as_array().ok_or(ProblemCode::WrongType)?;
    is_ok(
        (min_items..=max_items).contains(&colors.len()),
        ProblemCode::WrongLength,
    )?;
    colors.iter().try_for_each(check_color)
}

fn check_localized_text(
    value: Option<&Map<String, Value>>,
    max_length: usize,
) -> Result<(), ProblemCode> {
    let texts = value.ok_or(ProblemCode::WrongType)?;
    let has_every_language = texts.len() == LANGUAGES.len()
        && LANGUAGES
            .iter()
            .all(|language| texts.contains_key(*language));
    is_ok(has_every_language, ProblemCode::WrongType)?;
    texts
        .values()
        .try_for_each(|text| check_text(as_text(text)?, 0, max_length))
}

fn as_text(value: &Value) -> Result<&str, ProblemCode> {
    value.as_str().ok_or(ProblemCode::WrongType)
}

fn is_ok(condition: bool, problem: ProblemCode) -> Result<(), ProblemCode> {
    if condition { Ok(()) } else { Err(problem) }
}
