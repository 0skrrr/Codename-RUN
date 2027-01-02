use std::time::Duration;
use ureq::Agent;

const SERVER_URL: Option<&str> = option_env!("CODENAME_RUN_SERVER_URL");

pub fn configured_url() -> Option<&'static str> {
    SERVER_URL.filter(|url| !url.is_empty())
}

pub fn endpoint(server_url: &str, path: &str) -> String {
    format!("{}{path}", server_url.trim_end_matches('/'))
}

pub fn agent(timeout: Duration) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .build()
        .into()
}
