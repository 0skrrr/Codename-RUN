use super::super::error::RunError;
use super::{Outbox, UploadSummary, upload_waiting};
use crate::shared::{server::GameServer, session::Session};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{post, put},
};
use codename_run_api_contract::{FinishedRun, PLAYERS_PATH, RUN_PATH, RunId};
use codename_run_recorder::RunStore;
use semver::Version;
use serde_json::json;
use std::{
    fs,
    sync::{Arc, Mutex},
};
use tempfile::TempDir;
use tokio::net::TcpListener;

const FINISHED_RUN: &str = r#"{"type":"started","atMs":1000,"formatVersion":1,"platform":"android","appVersion":"0.0.1"}
{"type":"point","recordedAtMs":2000,"latitude":49.2,"longitude":17.6,"isMock":false}
{"type":"finished","atMs":3000}
"#;
const FIRST: RunId = RunId::from_u128(1);
const SECOND: RunId = RunId::from_u128(2);
const START_CODE: RunId = RunId::from_u128(3);

#[derive(Default)]
struct Received {
    registrations: usize,
    uploads: Vec<(RunId, FinishedRun)>,
    deletions: Vec<RunId>,
    refusal: Option<(u16, &'static str)>,
    has_no_run_routes: bool,
}

type SharedReceived = Arc<Mutex<Received>>;

struct Setup {
    outbox: Outbox,
    server: GameServer,
    received: SharedReceived,
    store: RunStore,
    _directory: TempDir,
}

impl Setup {
    async fn new() -> Self {
        let received = SharedReceived::default();
        let router = Router::new()
            .route(PLAYERS_PATH, post(register))
            .route(RUN_PATH, put(upload).delete(delete))
            .with_state(received.clone());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await });

        let directory = TempDir::new().unwrap();
        Self {
            outbox: Outbox::open(directory.path()).unwrap(),
            server: GameServer::new(
                Some(&url),
                Version::new(0, 1, 0),
                Arc::new(Session::in_directory(directory.path())),
            ),
            received,
            store: RunStore::open(directory.path()).unwrap(),
            _directory: directory,
        }
    }

    fn save_run(&self, id: RunId, journal: &str) {
        fs::write(self.store.journal_path(id), journal).unwrap();
    }

    fn refuse_with(&self, refusal: Option<(u16, &'static str)>) {
        self.received.lock().unwrap().refusal = refusal;
    }

    fn delete_run(&self, id: RunId) -> Result<(), RunError> {
        let is_known = self.server.session().token().unwrap().is_some();
        self.outbox.delete_run(id, is_known)
    }

    fn upload(&self) -> UploadSummary {
        tokio::task::block_in_place(|| upload_waiting(&self.outbox, &self.server)).unwrap()
    }
}

async fn register(State(received): State<SharedReceived>) -> Response {
    received.lock().unwrap().registrations += 1;
    let body = json!({ "playerId": RunId::from_u128(9), "token": "secret" });
    (StatusCode::CREATED, Json(body)).into_response()
}

async fn upload(
    State(received): State<SharedReceived>,
    Path(id): Path<RunId>,
    headers: HeaderMap,
    Json(run): Json<FinishedRun>,
) -> Response {
    assert_eq!(headers["authorization"], "Bearer secret");
    let mut received = received.lock().unwrap();
    if received.has_no_run_routes {
        return StatusCode::NOT_FOUND.into_response();
    }
    if let Some((status, code)) = received.refusal {
        let status = StatusCode::from_u16(status).unwrap();
        return (status, Json(json!({ "code": code }))).into_response();
    }
    received.uploads.push((id, run));
    StatusCode::CREATED.into_response()
}

async fn delete(State(received): State<SharedReceived>, Path(id): Path<RunId>) -> StatusCode {
    let mut received = received.lock().unwrap();
    if received.has_no_run_routes {
        return StatusCode::NOT_FOUND;
    }
    received.deletions.push(id);
    StatusCode::NO_CONTENT
}

const NOTHING_LEFT: UploadSummary = UploadSummary {
    waiting: 0,
    refused: 0,
};

#[tokio::test(flavor = "multi_thread")]
async fn each_finished_run_is_uploaded_once() {
    let setup = Setup::new().await;
    setup.save_run(FIRST, FINISHED_RUN);
    setup.outbox.save_start_code(FIRST, START_CODE).unwrap();
    let unfinished = FINISHED_RUN.lines().next().unwrap();
    setup.save_run(SECOND, &format!("{unfinished}\n"));

    assert_eq!(setup.upload(), NOTHING_LEFT);
    assert_eq!(setup.upload(), NOTHING_LEFT);

    let received = setup.received.lock().unwrap();
    assert_eq!(received.registrations, 1);
    assert_eq!(received.uploads.len(), 1);
    assert_eq!(received.uploads[0].0, FIRST);
    assert_eq!(received.uploads[0].1.point_count(), 1);
    assert_eq!(received.uploads[0].1.start_code, Some(START_CODE));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_without_a_database_gets_the_run_later() {
    let setup = Setup::new().await;
    setup.save_run(FIRST, FINISHED_RUN);
    setup.refuse_with(Some((503, "unavailable")));
    assert_eq!(setup.upload().waiting, 1);

    setup.refuse_with(None);

    assert_eq!(setup.upload(), NOTHING_LEFT);
    assert_eq!(setup.received.lock().unwrap().uploads.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_run_stays_on_the_phone_and_is_not_sent_again() {
    let setup = Setup::new().await;
    setup.save_run(FIRST, FINISHED_RUN);
    setup.refuse_with(Some((409, "runConflict")));
    let refused = UploadSummary {
        waiting: 0,
        refused: 1,
    };
    assert_eq!(setup.upload(), refused);

    setup.refuse_with(None);

    assert_eq!(setup.upload(), refused);
    assert!(setup.received.lock().unwrap().uploads.is_empty());
    assert!(setup.store.load(FIRST).is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_deleted_on_the_phone_is_deleted_on_the_server() {
    let setup = Setup::new().await;
    setup.save_run(FIRST, FINISHED_RUN);
    setup.upload();

    setup.delete_run(FIRST).unwrap();
    assert_eq!(setup.upload(), NOTHING_LEFT);
    setup.upload();

    assert_eq!(setup.received.lock().unwrap().deletions, [FIRST]);
    assert!(setup.store.load(FIRST).is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_deleted_before_any_upload_never_reaches_the_server() {
    let setup = Setup::new().await;
    setup.save_run(FIRST, FINISHED_RUN);

    setup.delete_run(FIRST).unwrap();
    setup.upload();

    let received = setup.received.lock().unwrap();
    assert_eq!(received.registrations, 0);
    assert!(received.uploads.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_that_does_not_know_runs_yet_gets_everything_later() {
    let setup = Setup::new().await;
    setup.save_run(FIRST, FINISHED_RUN);
    setup.upload();
    setup.delete_run(FIRST).unwrap();
    setup.save_run(SECOND, FINISHED_RUN);
    setup.received.lock().unwrap().has_no_run_routes = true;
    assert_eq!(setup.upload().waiting, 1);

    setup.received.lock().unwrap().has_no_run_routes = false;

    assert_eq!(setup.upload(), NOTHING_LEFT);
    let received = setup.received.lock().unwrap();
    assert_eq!(received.deletions, [FIRST]);
    assert_eq!(received.uploads.len(), 2);
}
