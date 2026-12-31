#![allow(clippy::unwrap_used)]

use codename_run_api_contract::{
    ErrorCode, FinishedRun, MAX_RUN_POINTS, RUN_FORMAT_VERSION, RunCursor, RunId, RunProblem,
    TrackPoint,
};
use serde_json::{Value, json};

type Change = fn(&mut FinishedRun);

fn run_json() -> Value {
    json!({
        "formatVersion": 1,
        "platform": "android",
        "appVersion": "0.0.1",
        "startedAtMs": 1_798_700_000_000_i64,
        "finishedAtMs": 1_798_700_010_000_i64,
        "segments": [{
            "startedAtMs": 1_798_700_000_000_i64,
            "endedAtMs": 1_798_700_010_000_i64,
            "points": [
                {
                    "recordedAtMs": 1_798_700_001_000_i64,
                    "gpsTimeMs": 1_798_700_000_900_i64,
                    "latitude": 49.2264,
                    "longitude": 17.6671,
                    "accuracyMeters": 4.5,
                    "altitudeMeters": 230.0,
                    "altitudeAccuracyMeters": 2.0,
                    "speedMetersPerSecond": 3.1,
                    "bearingDegrees": 90.5,
                    "isMock": false
                },
                {
                    "recordedAtMs": 1_798_700_002_000_i64,
                    "latitude": 49.2265,
                    "longitude": 17.6672,
                    "isMock": true
                }
            ]
        }]
    })
}

fn run() -> FinishedRun {
    serde_json::from_value(run_json()).unwrap()
}

#[test]
fn keeps_its_published_json_shape() {
    assert_eq!(serde_json::to_value(run()).unwrap(), run_json());
    assert_eq!(run().format_version, RUN_FORMAT_VERSION);
    assert_eq!(run().check(), Ok(()));
}

#[test]
fn rejects_unknown_fields_at_every_level() {
    for pointer in ["", "/segments/0", "/segments/0/points/0"] {
        let mut changed = run_json();
        changed.pointer_mut(pointer).unwrap()["extra"] = json!(1);

        assert!(
            serde_json::from_value::<FinishedRun>(changed).is_err(),
            "{pointer}"
        );
    }
}

#[test]
fn finds_impossible_runs() {
    let changes: [(Change, RunProblem); 6] = [
        (
            |run| run.format_version = 2,
            RunProblem::UnsupportedFormatVersion,
        ),
        (|run| run.started_at_ms = -1, RunProblem::TimeOutOfRange),
        (
            |run| run.finished_at_ms = run.started_at_ms - 1,
            RunProblem::EndsBeforeItStarts,
        ),
        (
            |run| run.segments[0].ended_at_ms = run.segments[0].started_at_ms - 1,
            RunProblem::EndsBeforeItStarts,
        ),
        (
            |run| run.segments[0].points[0].latitude = 90.1,
            RunProblem::PositionOutOfRange,
        ),
        (
            |run| run.segments[0].points[1].longitude = f64::NAN,
            RunProblem::PositionOutOfRange,
        ),
    ];
    for (change, problem) in changes {
        let mut changed = run();
        change(&mut changed);

        assert_eq!(changed.check(), Err(problem));
    }
}

#[test]
fn limits_the_number_of_points() {
    let mut long_run = run();
    let point: TrackPoint = long_run.segments[0].points[0].clone();
    long_run.segments[0].points = vec![point; MAX_RUN_POINTS];
    assert_eq!(long_run.check(), Ok(()));

    let another_segment = run().segments;
    long_run.segments.extend(another_segment);
    assert_eq!(long_run.check(), Err(RunProblem::TooManyPoints));
}

#[test]
fn older_apps_can_read_error_codes_added_later() {
    let code: ErrorCode = serde_json::from_value(json!("addedLater")).unwrap();

    assert_eq!(code, ErrorCode::Unknown);
}

#[test]
fn cursors_survive_the_trip_through_an_address() {
    let cursor = RunCursor {
        started_at_ms: 1_798_700_000_000,
        run_id: RunId::from_u128(7),
    };
    let text = String::from(cursor);

    assert_eq!(text, "1798700000000_00000000-0000-0000-0000-000000000007");
    assert_eq!(RunCursor::try_from(text), Ok(cursor));
    for invalid in [
        "",
        "_",
        "5",
        "5_x",
        "x_00000000-0000-0000-0000-000000000007",
    ] {
        assert!(
            RunCursor::try_from(invalid.to_owned()).is_err(),
            "{invalid}"
        );
    }
}
