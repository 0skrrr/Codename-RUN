use super::logbook::{Logbook, ProblemKind};
use crate::shared::geo::MS_PER_SECOND;
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header, response::Parts},
};
use codename_run_api_contract::{CLIENT_HEADER, Client, ErrorCode, ErrorResponse};
use hyper_util::{
    client::legacy::{Client as HttpClient, connect::HttpConnector},
    rt::TokioExecutor,
};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    io,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(120);
const JSON: &str = "application/json";

#[derive(Clone)]
pub struct WebClient {
    http: HttpClient<HttpConnector, Body>,
    address: String,
    log: Arc<Logbook>,
    delay_ms: [f64; 2],
}

pub struct Call<'a> {
    method: Method,
    label: &'static str,
    path: String,
    token: Option<&'a str>,
    client: Option<String>,
    headers: Vec<(&'static str, String)>,
    body: Option<Vec<u8>>,
    may_refuse: &'a [ErrorCode],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    pub status: StatusCode,
    pub code: Option<ErrorCode>,
}

pub struct Answer {
    pub status: StatusCode,
    pub cookie: Option<String>,
    body: Vec<u8>,
}

impl Answer {
    pub fn code(&self) -> Option<ErrorCode> {
        serde_json::from_slice::<ErrorResponse>(&self.body)
            .ok()
            .map(|response| response.code)
    }

    pub fn read<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        if self.body.is_empty() {
            return serde_json::from_str("null");
        }
        serde_json::from_slice(&self.body)
    }
}

impl<'a> Call<'a> {
    pub fn new(method: Method, label: &'static str, path: impl Into<String>) -> Self {
        Self {
            method,
            label,
            path: path.into(),
            token: None,
            client: None,
            headers: Vec::new(),
            body: None,
            may_refuse: &[],
        }
    }

    pub fn from(mut self, token: &'a str, client: &Client) -> Self {
        self.token = Some(token);
        self.by(client)
    }

    pub fn by(mut self, client: &Client) -> Self {
        self.client = Some(client.to_string());
        self
    }

    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }

    pub fn json(self, body: &impl Serialize) -> Self {
        self.bytes(serde_json::to_vec(body).unwrap_or_default())
    }

    pub fn bytes(mut self, body: Vec<u8>) -> Self {
        self.body = Some(body);
        self
    }

    pub fn may_refuse(mut self, codes: &'a [ErrorCode]) -> Self {
        self.may_refuse = codes;
        self
    }
}

impl WebClient {
    pub fn new(address: SocketAddr, log: Arc<Logbook>, delay_ms: [f64; 2]) -> Self {
        Self {
            http: HttpClient::builder(TokioExecutor::new()).build_http(),
            address: format!("http://{address}"),
            log,
            delay_ms,
        }
    }

    fn request(&self, call: &Call<'_>) -> Result<Request<Body>, axum::http::Error> {
        let url = format!("{}{}", self.address, call.path);
        let mut request = Request::builder().method(call.method.clone()).uri(url);
        if let Some(token) = call.token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        if let Some(client) = &call.client {
            request = request.header(CLIENT_HEADER, client);
        }
        for (name, value) in &call.headers {
            request = request.header(*name, value);
        }
        match &call.body {
            Some(body) => request
                .header(header::CONTENT_TYPE, JSON)
                .body(Body::from(body.clone())),
            None => request.body(Body::empty()),
        }
    }

    async fn exchange(&self, request: Request<Body>) -> Result<(Parts, Vec<u8>), io::Error> {
        let answer = self.http.request(request).await.map_err(io::Error::other)?;
        let (head, body) = answer.into_parts();
        let body = to_bytes(Body::new(body), usize::MAX).await;
        Ok((head, body.map_err(io::Error::other)?.to_vec()))
    }

    pub async fn send(&self, call: &Call<'_>) -> Result<Answer, io::Error> {
        self.travel().await;
        let request = self.request(call).map_err(io::Error::other)?;
        let started = Instant::now();
        let (head, body) = tokio::time::timeout(TIMEOUT, self.exchange(request)).await??;
        let status = head.status;
        let milliseconds = started.elapsed().as_secs_f64() * MS_PER_SECOND;
        self.log.answered(call.label, status.as_u16(), milliseconds);
        let cookie = head
            .headers
            .get(header::SET_COOKIE)
            .and_then(|cookie| cookie.to_str().ok())
            .and_then(|cookie| cookie.split(';').next())
            .map(str::to_owned);
        Ok(Answer {
            status,
            cookie,
            body,
        })
    }

    pub async fn ask<T: DeserializeOwned>(&self, call: Call<'_>) -> Result<T, Refusal> {
        let answer = match self.send(&call).await {
            Ok(answer) => answer,
            Err(error) => {
                let detail = format!("{}: no answer: {error}", call.label);
                self.log.report(ProblemKind::ServerFailed, detail);
                return Err(Refusal {
                    status: StatusCode::SERVICE_UNAVAILABLE,
                    code: None,
                });
            }
        };
        if answer.status.is_success() {
            return answer.read().map_err(|error| {
                let detail = format!("{}: unreadable answer: {error}", call.label);
                self.log.report(ProblemKind::UnexpectedAnswer, detail);
                Refusal {
                    status: answer.status,
                    code: None,
                }
            });
        }
        let refusal = Refusal {
            status: answer.status,
            code: answer.code(),
        };
        let is_expected = refusal
            .code
            .is_some_and(|code| call.may_refuse.contains(&code));
        if !is_expected {
            let kind = if answer.status.is_server_error() {
                ProblemKind::ServerFailed
            } else {
                ProblemKind::UnexpectedAnswer
            };
            let detail = format!("{}: {} {:?}", call.label, answer.status, refusal.code);
            self.log.report(kind, detail);
        }
        Err(refusal)
    }

    async fn travel(&self) {
        let [shortest, longest] = self.delay_ms;
        if longest > 0.0 {
            let share: f64 = rand::random();
            let delay = shortest + (longest - shortest) * share;
            tokio::time::sleep(Duration::from_secs_f64(delay / MS_PER_SECOND)).await;
        }
    }
}
