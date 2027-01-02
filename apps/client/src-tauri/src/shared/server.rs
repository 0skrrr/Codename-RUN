use super::{problem::Problem, session::Session};
use codename_run_api_contract::{
    CLIENT_HEADER, Client, ErrorCode, ErrorResponse, PLAYERS_PATH, Platform, RegisteredPlayer,
};
use semver::Version;
use serde::{Serialize, de::DeserializeOwned};
use std::{sync::Arc, time::Duration};
use ureq::{
    Agent, Body,
    http::{HeaderValue, Method, Request, Response, StatusCode, header},
};

const SERVER_URL: Option<&str> = option_env!("CODENAME_RUN_SERVER_URL");
const TIMEOUT: Duration = Duration::from_secs(20);
const MAX_ANSWER_BYTES: u64 = 64 * 1024 * 1024;

#[cfg(target_os = "android")]
pub const PLATFORM: Platform = Platform::Android;
#[cfg(target_os = "macos")]
pub const PLATFORM: Platform = Platform::Macos;
#[cfg(target_os = "windows")]
pub const PLATFORM: Platform = Platform::Windows;
#[cfg(target_os = "linux")]
pub const PLATFORM: Platform = Platform::Linux;

pub fn configured_url() -> Option<&'static str> {
    SERVER_URL.filter(|url| !url.is_empty())
}

pub fn endpoint(server_url: &str, path: &str) -> String {
    format!("{}{path}", server_url.trim_end_matches('/'))
}

#[derive(Clone)]
pub struct GameServer {
    agent: Agent,
    url: Option<String>,
    client: String,
    session: Arc<Session>,
}

pub enum Answer {
    NotModified,
    Body { text: String, etag: Option<String> },
}

impl GameServer {
    pub fn new(url: Option<&str>, version: Version, session: Arc<Session>) -> Self {
        let client = Client {
            platform: PLATFORM,
            version,
        };
        Self {
            agent: Agent::config_builder()
                .timeout_global(Some(TIMEOUT))
                .http_status_as_error(false)
                .build()
                .into(),
            url: url.map(str::to_owned),
            client: client.to_string(),
            session,
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.agent = Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .build()
            .into();
        self
    }

    pub fn is_configured(&self) -> bool {
        self.url.is_some()
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn ensure_player(&self) -> Result<(), Problem> {
        if self.session.token()?.is_some() {
            return Ok(());
        }
        let player: RegisteredPlayer = self.post_empty(PLAYERS_PATH)?;
        self.session.save(&player.token)
    }

    pub fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, Problem> {
        self.request(Method::GET, path, ()).and_then(read_json)
    }

    pub fn get_if_changed(&self, path: &str, etag: Option<&str>) -> Result<Answer, Problem> {
        let mut builder = self.builder(Method::GET, path)?;
        if let Some(etag) = etag {
            builder = builder.header(header::IF_NONE_MATCH, etag);
        }
        let request = builder.body(()).map_err(Problem::unexpected)?;
        let response = self.agent.run(request).map_err(Problem::unreachable)?;
        if response.status() == StatusCode::NOT_MODIFIED {
            return Ok(Answer::NotModified);
        }
        let response = accepted(response)?;
        let etag = response
            .headers()
            .get(header::ETAG)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        Ok(Answer::Body {
            text: read_text(response)?,
            etag,
        })
    }

    pub fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, Problem> {
        self.send_json(Method::POST, path, body).and_then(read_json)
    }

    pub fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T, Problem> {
        self.request(Method::POST, path, ()).and_then(read_json)
    }

    pub fn send(&self, method: Method, path: &str, body: &impl Serialize) -> Result<(), Problem> {
        self.send_json(method, path, body).map(drop)
    }

    pub fn delete(&self, path: &str) -> Result<(), Problem> {
        self.request(Method::DELETE, path, ()).map(drop)
    }

    fn send_json(
        &self,
        method: Method,
        path: &str,
        body: &impl Serialize,
    ) -> Result<Response<Body>, Problem> {
        let request = self
            .builder(method, path)?
            .header(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            )
            .body(serde_json::to_vec(body).map_err(Problem::unexpected)?)
            .map_err(Problem::unexpected)?;
        let response = self.agent.run(request).map_err(Problem::unreachable)?;
        accepted(response)
    }

    fn request(&self, method: Method, path: &str, body: ()) -> Result<Response<Body>, Problem> {
        let request = self
            .builder(method, path)?
            .body(body)
            .map_err(Problem::unexpected)?;
        let response = self.agent.run(request).map_err(Problem::unreachable)?;
        accepted(response)
    }

    fn builder(&self, method: Method, path: &str) -> Result<ureq::http::request::Builder, Problem> {
        let url = self.url.as_deref().ok_or(Problem::NotConfigured)?;
        let mut builder = Request::builder()
            .method(method)
            .uri(endpoint(url, path))
            .header(CLIENT_HEADER, &self.client);
        if let Some(token) = self.session.token()? {
            builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        Ok(builder)
    }
}

fn accepted(mut response: Response<Body>) -> Result<Response<Body>, Problem> {
    if response.status().is_success() {
        return Ok(response);
    }
    let code = response
        .body_mut()
        .read_json::<ErrorResponse>()
        .map_or(ErrorCode::Unknown, |error| error.code);
    Err(Problem::Refused(code))
}

fn read_json<T: DeserializeOwned>(response: Response<Body>) -> Result<T, Problem> {
    serde_json::from_str(&read_text(response)?).map_err(Problem::unexpected)
}

fn read_text(mut response: Response<Body>) -> Result<String, Problem> {
    response
        .body_mut()
        .with_config()
        .limit(MAX_ANSWER_BYTES)
        .read_to_string()
        .map_err(Problem::unreachable)
}
