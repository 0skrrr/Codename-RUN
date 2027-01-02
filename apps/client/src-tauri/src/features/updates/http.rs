use super::error::UpdateError;
use serde::de::DeserializeOwned;
use std::time::Duration;
use ureq::Agent;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

pub fn get_json<T: DeserializeOwned>(url: &str, query: &[(&str, &str)]) -> Result<T, UpdateError> {
    agent(REQUEST_TIMEOUT)
        .get(url)
        .query_pairs(query.iter().copied())
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .map_err(|_| UpdateError::Unreachable)
}

pub fn agent(timeout: Duration) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into()
}
