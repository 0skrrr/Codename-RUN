use crate::panel::Panel;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use serde_json::json;
use sqlx::PgPool;

const ACCENT: &str = "theme.light.ui.accent";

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
