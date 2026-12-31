#![allow(clippy::expect_used)]

use codename_run_api_contract::RunId;
use codename_run_recorder::{JournalReader, RecordingState, RunStore, StoreError};
use std::{fs, io::Write};
use tempfile::TempDir;

const STARTED: &str =
    r#"{"type":"started","atMs":1000,"formatVersion":1,"platform":"android","appVersion":"0.0.1"}"#;
const FIRST_POINT: &str = r#"{"type":"point","recordedAtMs":2000,"gpsTimeMs":1990,"latitude":49.2,"longitude":17.6,"accuracyMeters":4.5,"altitudeMeters":230.1,"altitudeAccuracyMeters":3,"speedMetersPerSecond":2.9,"bearingDegrees":180,"isMock":false}"#;
const SECOND_POINT: &str = r#"{"type":"point","recordedAtMs":3000,"latitude":49.2001,"longitude":17.6,"accuracyMeters":4.5,"isMock":true}"#;
const PAUSED: &str = r#"{"type":"paused","atMs":4000}"#;
const FINISHED: &str = r#"{"type":"finished","atMs":5000}"#;

const OLDER: RunId = RunId::from_u128(1);
const NEWER: RunId = RunId::from_u128(2);

fn store() -> (TempDir, RunStore) {
    let directory = TempDir::new().expect("a directory");
    let store = RunStore::open(&directory.path().join("runs")).expect("a store");
    (directory, store)
}

fn write(store: &RunStore, id: RunId, text: &str) {
    fs::write(store.journal_path(id), text).expect("a written journal");
}

fn lines(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

#[test]
fn a_finished_journal_becomes_a_run_the_server_accepts() {
    let (_directory, store) = store();
    write(
        &store,
        OLDER,
        &lines(&[STARTED, FIRST_POINT, SECOND_POINT, PAUSED, FINISHED]),
    );

    let run = store
        .load(OLDER)
        .expect("a run")
        .into_finished_run()
        .expect("a finished run");

    assert_eq!(run.check(), Ok(()));
    assert_eq!(run.point_count(), 2);
    assert_eq!(run.segments[0].points[0].gps_time_ms, Some(1990));
    assert!(run.segments[0].points[1].is_mock);
    assert_eq!(run.segments[0].ended_at_ms, 4000);
    assert_eq!(run.finished_at_ms, 5000);
}

#[test]
fn a_half_written_last_line_loses_only_that_line() {
    let (_directory, store) = store();
    let torn = &SECOND_POINT[..40];
    write(
        &store,
        OLDER,
        &format!("{}{torn}", lines(&[STARTED, FIRST_POINT])),
    );

    store.finish_interrupted(OLDER).expect("a finished run");

    let recording = store.load(OLDER).expect("a run");
    assert_eq!(recording.state(), RecordingState::Finished);
    assert_eq!(recording.last_saved_ms(), 2000);
    let run = recording.into_finished_run().expect("a finished run");
    assert_eq!(run.point_count(), 1);
}

#[test]
fn a_reader_returns_each_entry_once_and_waits_for_whole_lines() {
    let (_directory, store) = store();
    let (first_half, second_half) = SECOND_POINT.split_at(30);
    write(
        &store,
        OLDER,
        &format!("{}{first_half}", lines(&[STARTED, FIRST_POINT])),
    );
    let mut reader = JournalReader::new(&store.journal_path(OLDER));

    assert_eq!(reader.read_new_entries().expect("entries").len(), 2);
    assert_eq!(reader.read_new_entries().expect("entries").len(), 0);

    let mut journal = fs::OpenOptions::new()
        .append(true)
        .open(store.journal_path(OLDER))
        .expect("the journal");
    writeln!(journal, "{second_half}").expect("a written line");

    assert_eq!(reader.read_new_entries().expect("entries").len(), 1);
}

#[test]
fn runs_are_listed_newest_first_and_broken_files_are_skipped() {
    let (_directory, store) = store();
    write(&store, OLDER, &lines(&[STARTED, FINISHED]));
    write(
        &store,
        NEWER,
        &lines(&[
            &STARTED.replace("1000", "9000"),
            &FINISHED.replace("5000", "9500"),
        ]),
    );
    write(&store, RunId::from_u128(3), "not a journal\n");

    let ids: Vec<RunId> = store
        .newest_first()
        .expect("runs")
        .iter()
        .map(|run| run.id)
        .collect();

    assert_eq!(ids, [NEWER, OLDER]);
}

#[test]
fn only_finished_runs_can_be_deleted() {
    let (_directory, store) = store();
    write(&store, OLDER, &lines(&[STARTED, FIRST_POINT]));

    assert!(matches!(
        store.delete_finished(OLDER),
        Err(StoreError::StillRecording)
    ));

    store.finish_interrupted(OLDER).expect("a finished run");
    store.delete_finished(OLDER).expect("a deleted run");

    assert!(matches!(store.load(OLDER), Err(StoreError::NotFound)));
}
