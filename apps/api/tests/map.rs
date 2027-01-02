#![allow(clippy::unwrap_used)]

use axum::{
    body::{Body, to_bytes},
    http::{Request, Response, StatusCode, header},
};
use codename_run_api::{BasePath, Database, build_router};
use codename_run_api_contract::{
    ErrorCode, ErrorResponse, MAP_AREAS_PATH, MapAreaList, map_area_path,
};
use serde::de::DeserializeOwned;
use tower::ServiceExt;

const MAX_BODY_BYTES: usize = 5_000_000;
const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];

async fn get(uri: &str) -> Response<Body> {
    build_router(&BasePath::default(), Database::not_set_up())
        .unwrap()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn json<T: DeserializeOwned>(response: Response<Body>) -> T {
    let body = to_bytes(response.into_body(), MAX_BODY_BYTES)
        .await
        .unwrap();
    serde_json::from_slice(&body).unwrap()
}

#[tokio::test]
async fn every_listed_area_can_be_downloaded() {
    let list: MapAreaList = json(get(MAP_AREAS_PATH).await).await;

    assert!(!list.areas.is_empty());
    for area in list.areas {
        assert!(area.bounds.west < area.center.longitude);
        assert!(area.center.longitude < area.bounds.east);
        assert!(area.bounds.south < area.center.latitude);
        assert!(area.center.latitude < area.bounds.north);
        let response = get(&map_area_path(&area.id)).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_ENCODING], "gzip");
        let body = to_bytes(response.into_body(), MAX_BODY_BYTES)
            .await
            .unwrap();
        assert!(body.starts_with(&GZIP_MAGIC));
    }
}

#[tokio::test]
async fn an_unknown_area_is_not_found() {
    let response = get(&map_area_path("atlantis")).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        json::<ErrorResponse>(response).await.code,
        ErrorCode::MapAreaNotFound
    );
}
