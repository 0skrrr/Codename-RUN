use super::error::UpdateError;
use serde::de::DeserializeOwned;
use std::time::Duration;
use ureq::Agent;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

pub fn get_json<T: DeserializeOwned>(url: &str, query: &[(&str, &str)]) -> Result<T, UpdateError> {
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        .build()
        .into();
    agent
        .get(url)
        .query_pairs(query.iter().copied())
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .map_err(|_| UpdateError::Unreachable)
}
