use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

const LOOKS_JSON: &str = include_str!("../catalog/looks.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub id: String,
    pub settings: BTreeMap<String, Value>,
}

impl Look {
    pub fn built_in() -> Result<Vec<Self>, serde_json::Error> {
        serde_json::from_str(LOOKS_JSON)
    }
}
