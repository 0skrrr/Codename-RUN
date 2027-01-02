use super::track_part::TrackPart;
use codename_run_api_contract::{
    FinishedRun, FinishedWatchRun, MAX_WATCH_RUN_SEGMENTS, Platform, RUN_FORMAT_VERSION,
    TrackSegment, WatchSegmentTimes,
};

const MS_PER_SECOND: i64 = 1000;

pub fn assemble(finished: FinishedWatchRun, parts: &[Vec<u8>]) -> Option<FinishedRun> {
    if finished.segments.len() > MAX_WATCH_RUN_SEGMENTS {
        return None;
    }
    let mut segments = finished
        .segments
        .iter()
        .map(empty_segment)
        .collect::<Option<Vec<_>>>()?;
    for part in parts {
        let part = TrackPart::parse(part)?;
        segments
            .get_mut(part.segment_index)?
            .points
            .extend(part.track_points(finished.activity));
    }
    let run = FinishedRun {
        format_version: RUN_FORMAT_VERSION,
        platform: Platform::Garmin,
        app_version: finished.app_version,
        started_at_ms: to_ms(finished.started_at_seconds)?,
        finished_at_ms: to_ms(finished.finished_at_seconds)?,
        activity: Some(finished.activity),
        kind: Some(finished.kind),
        start_code: None,
        segments,
    };
    run.check().is_ok().then_some(run)
}

fn empty_segment(
    WatchSegmentTimes(started_at, ended_at): &WatchSegmentTimes,
) -> Option<TrackSegment> {
    Some(TrackSegment {
        started_at_ms: to_ms(*started_at)?,
        ended_at_ms: to_ms(*ended_at)?,
        points: Vec::new(),
    })
}

fn to_ms(seconds: i64) -> Option<i64> {
    seconds.checked_mul(MS_PER_SECOND)
}
