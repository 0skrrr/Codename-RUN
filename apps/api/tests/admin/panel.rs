use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use codename_run_api::{BasePath, Database, build_router, invite_owner};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::time::{SystemTime, UNIX_EPOCH};
use totp_rs::{Builder, Secret, Totp};
use tower::ServiceExt;

const MAX_BODY_BYTES: usize = 1_000_000;
pub const PASSWORD: &str = "four hills over Zlín";
const CODE_SECONDS: u64 = 30;

pub struct Answer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

impl Answer {
    pub fn assert_refused(&self, status: StatusCode, code: &str) {
        assert_eq!((self.status, &self.body["code"]), (status, &json!(code)));
    }

    pub fn cookie(&self) -> String {
        let cookie = self.headers[header::SET_COOKIE].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }
}

pub struct Panel {
    pub server: Router,
    pub database: Database,
    pub cookie: Option<String>,
}

impl Panel {
    pub fn new(pool: PgPool) -> Self {
        let database = Database::from_pool(pool);
        let base_path: BasePath = "/run/".parse().unwrap();
        Self {
            server: build_router(&base_path, database.clone()).unwrap(),
            database,
            cookie: None,
        }
    }

    pub async fn signed_in_owner(pool: PgPool) -> Self {
        let mut panel = Self::new(pool);
        let invite = invite_owner(&panel.database, "Oskar").await.unwrap();
        let (answer, _) = panel.accept(&invite).await;
        assert_eq!(answer.status, StatusCode::OK);
        panel.cookie = Some(answer.cookie());
        panel
    }

    pub fn signed_in_as(&self, answer: &Answer) -> Self {
        Self {
            server: self.server.clone(),
            database: self.database.clone(),
            cookie: Some(answer.cookie()),
        }
    }

    pub async fn send(&self, request: Request<Body>) -> Answer {
        let response = self.server.clone().oneshot(request).await.unwrap();
        let (status, headers) = (response.status(), response.headers().clone());
        let body = to_bytes(response.into_body(), MAX_BODY_BYTES)
            .await
            .unwrap();
        Answer {
            status,
            headers,
            body: serde_json::from_slice(&body).unwrap_or(Value::Null),
        }
    }

    pub async fn call(&self, method: Method, path: &str, body: Value) -> Answer {
        let mut request = Request::builder()
            .method(method)
            .uri(format!("/run/v1/admin{path}"))
            .header("sec-fetch-site", "same-origin")
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = &self.cookie {
            request = request.header(header::COOKIE, cookie);
        }
        self.send(request.body(Body::from(body.to_string())).unwrap())
            .await
    }

    pub async fn get(&self, path: &str) -> Answer {
        self.call(Method::GET, path, Value::Null).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Answer {
        self.call(Method::POST, path, body).await
    }

    pub async fn accept(&self, invite: &str) -> (Answer, Totp) {
        let opened = self.post("/invite/open", json!({"token": invite})).await;
        assert_eq!(opened.status, StatusCode::OK);
        let secret = opened.body["authenticator"]["secret"].as_str().unwrap();
        let codes = Builder::new()
            .with_secret(Secret::try_from_base32(secret).unwrap())
            .build()
            .unwrap();
        let request = json!({"token": invite, "password": PASSWORD, "code": code(&codes, 0)});
        (self.post("/invite/accept", request).await, codes)
    }

    pub async fn sign_in(&self, password: &str, code: &str) -> Answer {
        let credentials = json!({"name": " OSKAR ", "password": password, "code": code});
        self.post("/session", credentials).await
    }

    pub async fn publish(&self, based_on: i64, settings: Value) -> Answer {
        let document = json!({"settings": settings, "texts": {}});
        let publication = json!({"basedOn": based_on, "note": "Test", "document": document});
        self.post("/settings/revisions", publication).await
    }

    pub async fn app_config(&self, known: Option<&str>) -> Answer {
        let mut request = Request::get("/run/v1/app-config");
        if let Some(known) = known {
            request = request.header(header::IF_NONE_MATCH, known);
        }
        self.send(request.body(Body::empty()).unwrap()).await
    }
}

pub fn code(codes: &Totp, steps_ahead: u64) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    codes
        .generate(now.as_secs() + steps_ahead * CODE_SECONDS)
        .to_string()
}
