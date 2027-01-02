use codename_run_api_contract::FinishedRun;

pub fn moved_in_time(mut run: FinishedRun, by_ms: i64) -> FinishedRun {
    run.started_at_ms += by_ms;
    run.finished_at_ms += by_ms;
    for segment in &mut run.segments {
        segment.started_at_ms += by_ms;
        segment.ended_at_ms += by_ms;
        for point in &mut segment.points {
            point.recorded_at_ms += by_ms;
            point.gps_time_ms = point.gps_time_ms.map(|time| time + by_ms);
        }
    }
    run
}

pub fn ended_at(run: FinishedRun, finished_at_ms: i64) -> FinishedRun {
    let by_ms = finished_at_ms - run.finished_at_ms;
    moved_in_time(run, by_ms)
}
