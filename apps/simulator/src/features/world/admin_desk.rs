use super::web_client::{Call, Refusal, WebClient};
use axum::http::Method;
use codename_run_api::{Database, invite_owner};
use codename_run_api_contract::{
    HeldRunList, PlayerId, ReviewDecision, RunId, StrategicPointChange,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, error::Error, time::SystemTime};
use totp_rs::{Builder, Secret};
use uuid::Uuid;

const ADMIN_PATH: &str = "/v1/admin";
const ADMIN_NAME: &str = "Simulator";
const SAME_ORIGIN: (&str, &str) = ("sec-fetch-site", "same-origin");

pub type HeldRunKey = (PlayerId, RunId);

pub struct AdminDesk {
    web: WebClient,
    cookie: String,
}

#[derive(Deserialize)]
struct Settings {
    revision: i64,
}

#[derive(Deserialize)]
struct Opened {
    authenticator: Authenticator,
}

#[derive(Deserialize)]
struct Authenticator {
    secret: String,
}

fn call(method: Method, label: &'static str, path: &str) -> Call<'static> {
    Call::new(method, label, format!("{ADMIN_PATH}/{path}")).header(SAME_ORIGIN.0, SAME_ORIGIN.1)
}

impl AdminDesk {
    pub async fn open(database: &Database, web: WebClient) -> Result<Self, Box<dyn Error>> {
        let invite = invite_owner(database, ADMIN_NAME).await?;
        let opening =
            call(Method::POST, "admin: open invite", "invite/open").json(&json!({"token": invite}));
        let opened: Opened = web.send(&opening).await?.read()?;
        let codes = Builder::new()
            .with_secret(Secret::try_from_base32(&opened.authenticator.secret)?)
            .build()?;
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?;
        let acceptance = json!({
            "token": invite,
            "password": Uuid::new_v4().to_string(),
            "code": codes.generate(now.as_secs()).to_string(),
        });
        let accepting =
            call(Method::POST, "admin: accept invite", "invite/accept").json(&acceptance);
        let cookie = web
            .send(&accepting)
            .await?
            .cookie
            .ok_or("the admin could not sign in")?;
        Ok(Self { web, cookie })
    }

    fn call(&self, method: Method, label: &'static str, path: &str) -> Call<'static> {
        call(method, label, path).header("cookie", self.cookie.clone())
    }

    pub async fn publish(&self, settings: &BTreeMap<String, Value>) -> Result<(), Box<dyn Error>> {
        if settings.is_empty() {
            return Ok(());
        }
        let current: Settings = self
            .web
            .send(&self.call(Method::GET, "admin: settings", "settings"))
            .await?
            .read()?;
        let publication = json!({
            "basedOn": current.revision,
            "note": "Simulation",
            "document": {"settings": settings, "texts": {}},
        });
        let answer = self
            .web
            .send(
                &self
                    .call(
                        Method::POST,
                        "admin: publish settings",
                        "settings/revisions",
                    )
                    .json(&publication),
            )
            .await?;
        if !answer.status.is_success() {
            let reason: Value = answer.read().unwrap_or_default();
            return Err(format!("the server refused the settings: {reason}").into());
        }
        Ok(())
    }

    pub async fn add_point(&self, point: &StrategicPointChange) -> Result<(), Refusal> {
        let call = self.call(Method::POST, "admin: add point", "strategic-points");
        self.web.ask(call.json(point)).await
    }

    pub async fn held_runs(&self) -> Result<HeldRunList, Refusal> {
        let call = self.call(Method::GET, "admin: held runs", "held-runs?offset=0");
        self.web.ask(call).await
    }

    pub async fn decide(&self, run: HeldRunKey, decision: ReviewDecision) -> Result<(), Refusal> {
        let path = format!("held-runs/{}/{}/decision", run.0, run.1);
        let body = json!({"decision": decision, "note": ""});
        let call = self.call(Method::POST, "admin: decide", &path).json(&body);
        self.web.ask::<Value>(call).await.map(|_| ())
    }

    pub async fn suspend(&self, player_id: PlayerId) -> Result<(), Refusal> {
        let path = format!("players/{player_id}/suspension");
        let call = self.call(Method::POST, "admin: suspend player", &path);
        self.web
            .ask::<Value>(call.json(&json!({"note": ""})))
            .await
            .map(|_| ())
    }
}
