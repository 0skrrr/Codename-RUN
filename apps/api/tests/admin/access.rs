use crate::panel::{Answer, PASSWORD, Panel, code};
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use codename_run_api::invite_owner;
use serde_json::{Value, json};
use sqlx::PgPool;
use totp_rs::{Builder, Secret};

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
    for path in [
        "/admins",
        "/settings",
        "/settings/revisions",
        "/log",
        "/held-runs",
        "/players",
        "/reports",
        "/strategic-points",
    ] {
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
