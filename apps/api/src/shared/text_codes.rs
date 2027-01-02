use super::api_error::ApiError;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

pub fn to_text(value: impl Serialize) -> Result<String, ApiError> {
    serde_json::to_value(value)
        .and_then(serde_json::from_value)
        .map_err(ApiError::unavailable)
}

pub fn from_text<T: DeserializeOwned>(text: String) -> Result<T, ApiError> {
    serde_json::from_value(Value::String(text)).map_err(ApiError::unavailable)
}
