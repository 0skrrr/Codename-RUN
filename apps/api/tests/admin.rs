#![allow(clippy::unwrap_used)]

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
const PASSWORD: &str = "four hills over Zlín";
const ACCENT: &str = "theme.light.ui.accent";
const CODE_SECONDS: u64 = 30;

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

impl Answer {
    fn assert_refused(&self, status: StatusCode, code: &str) {
        assert_eq!((self.status, &self.body["code"]), (status, &json!(code)));
    }

    fn cookie(&self) -> String {
        let cookie = self.headers[header::SET_COOKIE].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }
}

struct Panel {
    server: Router,
    database: Database,
    cookie: Option<String>,
}

impl Panel {
    fn new(pool: PgPool) -> Self {
        let database = Database::from_pool(pool);
        let base_path: BasePath = "/run/".parse().unwrap();
        Self {
            server: build_router(&base_path, database.clone()).unwrap(),
            database,
            cookie: None,
        }
    }

    async fn signed_in_owner(pool: PgPool) -> Self {
        let mut panel = Self::new(pool);
        let invite = invite_owner(&panel.database, "Oskar").await.unwrap();
        let (answer, _) = panel.accept(&invite).await;
        assert_eq!(answer.status, StatusCode::OK);
        panel.cookie = Some(answer.cookie());
        panel
    }

    fn signed_in_as(&self, answer: &Answer) -> Self {
        Self {
            server: self.server.clone(),
            database: self.database.clone(),
            cookie: Some(answer.cookie()),
        }
    }

    async fn send(&self, request: Request<Body>) -> Answer {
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

    async fn call(&self, method: Method, path: &str, body: Value) -> Answer {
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

    async fn get(&self, path: &str) -> Answer {
        self.call(Method::GET, path, Value::Null).await
    }

    async fn post(&self, path: &str, body: Value) -> Answer {
        self.call(Method::POST, path, body).await
    }

    async fn accept(&self, invite: &str) -> (Answer, Totp) {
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

    async fn sign_in(&self, password: &str, code: &str) -> Answer {
        let credentials = json!({"name": " OSKAR ", "password": password, "code": code});
        self.post("/session", credentials).await
    }

    async fn publish(&self, based_on: i64, settings: Value) -> Answer {
        let document = json!({"settings": settings, "texts": {}});
        let publication = json!({"basedOn": based_on, "note": "Test", "document": document});
        self.post("/settings/revisions", publication).await
    }

    async fn app_config(&self, known: Option<&str>) -> Answer {
        let mut request = Request::get("/run/v1/app-config");
        if let Some(known) = known {
            request = request.header(header::IF_NONE_MATCH, known);
        }
        self.send(request.body(Body::empty()).unwrap()).await
    }
}

fn code(codes: &Totp, steps_ahead: u64) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    codes
        .generate(now.as_secs() + steps_ahead * CODE_SECONDS)
        .to_string()
}

#[sqlx::test(migrations = false)]
async fn an_invite_works_once_and_leads_to_a_session(pool: PgPool) {
    let panel = Panel::new(pool);
    panel
        .get("/session")
        .await
        .assert_refused(StatusCode::UNAUTHORIZED, "signedOut");
    let replaced = invite_owner(&panel.database, "oskar").await.unwrap();
    let invite = invite_owner(&panel.database, "oskar").await.unwrap();
    panel
        .post("/invite/open", json!({"token": replaced}))
        .await
        .assert_refused(StatusCode::UNAUTHORIZED, "inviteNotValid");

    let (accepted, _) = panel.accept(&invite).await;
    let cookie = accepted.headers[header::SET_COOKIE].to_str().unwrap();
    for part in [
        "Path=/run/v1/admin;",
        "HttpOnly",
        "Secure",
        "SameSite=Strict",
    ] {
        assert!(cookie.contains(part), "{cookie}");
    }
    let owner = panel.signed_in_as(&accepted);
    assert_eq!(owner.get("/session").await.body["role"], "owner");
    panel
        .post("/invite/open", json!({"token": invite}))
        .await
        .assert_refused(StatusCode::UNAUTHORIZED, "inviteNotValid");

    owner.call(Method::DELETE, "/session", Value::Null).await;
    owner
        .get("/session")
        .await
        .assert_refused(StatusCode::UNAUTHORIZED, "signedOut");
}

#[sqlx::test(migrations = false)]
async fn a_weak_password_is_refused(pool: PgPool) {
    let panel = Panel::new(pool);
    let invite = invite_owner(&panel.database, "oskar").await.unwrap();
    let opened = panel.post("/invite/open", json!({"token": invite})).await;
    let secret = opened.body["authenticator"]["secret"].as_str().unwrap();
    let codes = Builder::new()
        .with_secret(Secret::try_from_base32(secret).unwrap())
        .build()
        .unwrap();

    for password in ["short", "my name is Oskar!"] {
        let request = json!({"token": invite, "password": password, "code": code(&codes, 0)});
        panel
            .post("/invite/accept", request)
            .await
            .assert_refused(StatusCode::BAD_REQUEST, "passwordTooWeak");
    }
}

#[sqlx::test(migrations = false)]
async fn signing_in_needs_the_password_and_a_fresh_code(pool: PgPool) {
    let panel = Panel::new(pool);
    let invite = invite_owner(&panel.database, "oskar").await.unwrap();
    let (_, codes) = panel.accept(&invite).await;
    let refused = |answer: Answer| {
        answer.assert_refused(StatusCode::UNAUTHORIZED, "signInRefused");
    };

    refused(panel.sign_in("not the password", &code(&codes, 1)).await);
    refused(panel.sign_in(PASSWORD, "12345").await);
    let next_code = code(&codes, 1);
    assert_eq!(
        panel.sign_in(PASSWORD, &next_code).await.status,
        StatusCode::OK
    );
    refused(panel.sign_in(PASSWORD, &next_code).await);
}

#[sqlx::test(migrations = false)]
async fn guessing_is_stopped(pool: PgPool) {
    let panel = Panel::new(pool);
    let invite = invite_owner(&panel.database, "oskar").await.unwrap();
    let (_, codes) = panel.accept(&invite).await;
    for _ in 0..10 {
        panel
            .sign_in("guess", "000000")
            .await
            .assert_refused(StatusCode::UNAUTHORIZED, "signInRefused");
    }

    panel
        .sign_in(PASSWORD, &code(&codes, 1))
        .await
        .assert_refused(StatusCode::TOO_MANY_REQUESTS, "tooManyAttempts");
}

#[sqlx::test(migrations = false)]
async fn requests_from_other_sites_are_refused(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    for site in [None, Some("cross-site"), Some("same-site")] {
        let mut request = Request::post("/run/v1/admin/admins")
            .header(header::COOKIE, panel.cookie.as_ref().unwrap())
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(site) = site {
            request = request.header("sec-fetch-site", site);
        }
        let body = Body::from(r#"{"name":"intruder","role":"owner"}"#);
        panel
            .send(request.body(body).unwrap())
            .await
            .assert_refused(StatusCode::FORBIDDEN, "notAllowed");
    }
}

#[sqlx::test(migrations = false)]
async fn nothing_is_readable_or_changeable_when_signed_out(pool: PgPool) {
    let panel = Panel::new(pool);
    for path in ["/admins", "/settings", "/settings/revisions", "/log"] {
        panel
            .get(path)
            .await
            .assert_refused(StatusCode::UNAUTHORIZED, "signedOut");
    }
    panel
        .publish(0, json!({}))
        .await
        .assert_refused(StatusCode::UNAUTHORIZED, "signedOut");
}

#[sqlx::test(migrations = false)]
async fn only_owners_manage_admins(pool: PgPool) {
    let owner = Panel::signed_in_owner(pool).await;
    let added = owner
        .post("/admins", json!({"name": "helper", "role": "admin"}))
        .await;
    assert_eq!(added.status, StatusCode::CREATED);
    owner
        .post("/admins", json!({"name": "Helper", "role": "admin"}))
        .await
        .assert_refused(StatusCode::CONFLICT, "adminExists");
    let (joined, _) = owner.accept(added.body["token"].as_str().unwrap()).await;
    let helper = owner.signed_in_as(&joined);

    helper
        .post("/admins", json!({"name": "friend", "role": "owner"}))
        .await
        .assert_refused(StatusCode::FORBIDDEN, "notAllowed");
    let admins = helper.get("/admins").await.body;
    let id_of = |name: &str| {
        let admins = admins.as_array().unwrap();
        let admin = admins.iter().find(|admin| admin["name"] == name).unwrap();
        format!("/admins/{}", admin["id"].as_str().unwrap())
    };
    owner
        .call(Method::DELETE, &id_of("oskar"), Value::Null)
        .await
        .assert_refused(StatusCode::FORBIDDEN, "cannotRemoveYourself");
    let removed = owner
        .call(Method::DELETE, &id_of("helper"), Value::Null)
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    helper
        .get("/session")
        .await
        .assert_refused(StatusCode::UNAUTHORIZED, "signedOut");
}

#[sqlx::test(migrations = false)]
async fn a_published_change_reaches_the_apps_and_can_be_undone(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let before = panel.app_config(None).await;
    let known = before.headers[header::ETAG].to_str().unwrap();
    assert_eq!(
        panel.app_config(Some(known)).await.status,
        StatusCode::NOT_MODIFIED
    );

    let published = panel.publish(0, json!({ACCENT: "#0b6b3a"})).await;
    assert_eq!(published.body, json!({"revision": 1}));
    let after = panel.app_config(Some(known)).await;
    assert_eq!(after.status, StatusCode::OK);
    assert_eq!(after.body["theme"]["light"]["ui"]["accent"], "#0b6b3a");

    let undone = panel
        .post("/settings/revisions/0/restore", json!({"basedOn": 1}))
        .await;
    assert_eq!(undone.body, json!({"revision": 2}));
    let restored = panel.app_config(None).await;
    assert_eq!(restored.body["theme"], before.body["theme"]);

    let log = panel.get("/log").await.body;
    assert_eq!(log[0]["action"], "settingsRestored");
    assert_eq!(log[1]["action"], "settingsPublished");
    assert_eq!(log[1]["adminName"], "oskar");
}

#[sqlx::test(migrations = false)]
async fn bad_or_outdated_changes_are_refused(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    let refused = panel.publish(0, json!({ACCENT: "#ffffff"})).await;
    refused.assert_refused(StatusCode::UNPROCESSABLE_ENTITY, "settingsRefused");
    assert_eq!(refused.body["problems"][0]["code"], "lowContrast");
    assert_eq!(panel.app_config(None).await.body["revision"], 0);

    assert_eq!(
        panel.publish(0, json!({})).await.status,
        StatusCode::CREATED
    );
    panel
        .publish(0, json!({}))
        .await
        .assert_refused(StatusCode::CONFLICT, "settingsChanged");
}

#[sqlx::test(migrations = false)]
async fn only_differences_from_the_defaults_are_stored(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    panel
        .publish(
            0,
            json!({"theme.mode": "auto", "app.switches.showStandings": false}),
        )
        .await;

    let settings = panel.get("/settings").await.body;
    assert_eq!(
        settings["document"]["settings"],
        json!({"app.switches.showStandings": false})
    );
}

#[sqlx::test(migrations = false)]
async fn the_watch_follows_the_switches(pool: PgPool) {
    let panel = Panel::signed_in_owner(pool).await;
    panel
        .publish(0, json!({"app.switches.uploadsEnabled": false}))
        .await;
    let request = Request::get("/run/v1/app-config/watch");
    let watch = panel.send(request.body(Body::empty()).unwrap()).await;

    assert_eq!(watch.body["isUploadingEnabled"], false);
    assert_eq!(watch.body["isRecordingEnabled"], true);
}
