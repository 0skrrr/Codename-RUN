use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProblemCode {
    UnknownKey,
    WrongType,
    OutOfRange,
    NotAnOption,
    InvalidColor,
    WrongLength,
    InvalidCharacters,
    LowContrast,
    MissingText,
    MinimumAboveMaximum,
    PlaceholdersDiffer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub key: String,
    pub code: ProblemCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_key: Option<String>,
}

impl Problem {
    pub fn new(key: impl Into<String>, code: ProblemCode) -> Self {
        Self {
            key: key.into(),
            code,
            other_key: None,
        }
    }

    pub fn between(
        key: impl Into<String>,
        other_key: impl Into<String>,
        code: ProblemCode,
    ) -> Self {
        Self {
            other_key: Some(other_key.into()),
            ..Self::new(key, code)
        }
    }
}
