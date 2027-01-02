use crate::geo::MS_PER_SECOND;
use codename_run_api_contract::FinishedRun;

const MAX_CLOCK_DIFFERENCE_MS: i64 = 120 * MS_PER_SECOND;

pub fn clock_difference_ms(run: &FinishedRun) -> Option<i64> {
    let mut differences: Vec<i64> = run
        .segments
        .iter()
        .flat_map(|segment| &segment.points)
        .filter_map(|point| point.recorded_at_ms.checked_sub(point.gps_time_ms?))
        .collect();
    let middle = differences.len() / 2;
    if differences.is_empty() {
        return None;
    }
    let (_, difference, _) = differences.select_nth_unstable(middle);
    (difference.saturating_abs() > MAX_CLOCK_DIFFERENCE_MS).then_some(*difference)
}

pub fn on_gps_time(mut run: FinishedRun) -> FinishedRun {
    let Some(difference) = clock_difference_ms(&run) else {
        return run;
    };
    let correct = |time: &mut i64| *time = time.saturating_sub(difference);
    correct(&mut run.started_at_ms);
    correct(&mut run.finished_at_ms);
    for segment in &mut run.segments {
        correct(&mut segment.started_at_ms);
        correct(&mut segment.ended_at_ms);
        for point in &mut segment.points {
            correct(&mut point.recorded_at_ms);
        }
    }
    run
}
