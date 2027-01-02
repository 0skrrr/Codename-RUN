use crate::{
    geo::{MS_PER_SECOND, speed_kmh},
    settings::GameRules,
};
use codename_run_api_contract::{Activity, FinishedRun, TrackPoint, TrackSegment};
use h3o::LatLng;

const SPEED_WINDOW_MS: i64 = 20 * MS_PER_SECOND;
const MIN_MOVEMENT_METERS: f64 = 5.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Fix {
    pub at_ms: i64,
    pub position: LatLng,
    pub steps_per_minute: Option<f64>,
    pub speed_kmh: Option<f64>,
}

pub type Stretch = Vec<Fix>;

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub stretches: Vec<Stretch>,
    pub counted_stretches: Vec<Stretch>,
    pub distance_meters: f64,
    pub counted_distance_meters: f64,
    pub moving_ms: i64,
}

impl Track {
    pub fn read(run: &FinishedRun, rules: &GameRules) -> Self {
        let max_kmh = match run.activity.unwrap_or_default() {
            Activity::Run => rules.anti_cheat.run_max_kmh,
            Activity::Ride => rules.anti_cheat.ride_max_kmh,
        };
        let stretches: Vec<Stretch> = run
            .segments
            .iter()
            .flat_map(|segment| stretches_of(segment, rules))
            .collect();
        let counted_stretches: Vec<Stretch> = stretches
            .iter()
            .flat_map(|stretch| slow_enough_parts(stretch, max_kmh))
            .collect();
        Self {
            distance_meters: total_distance(&stretches),
            counted_distance_meters: total_distance(&counted_stretches),
            moving_ms: stretches.iter().map(|stretch| duration_ms(stretch)).sum(),
            stretches,
            counted_stretches,
        }
    }

    pub fn average_kmh(&self) -> f64 {
        speed_kmh(self.distance_meters, self.moving_ms)
    }

    pub fn too_fast_percent(&self) -> f64 {
        if self.distance_meters <= 0.0 {
            return 0.0;
        }
        let too_fast = (self.distance_meters - self.counted_distance_meters).max(0.0);
        too_fast / self.distance_meters * 100.0
    }

    pub fn first(&self) -> Option<&Fix> {
        self.stretches.first()?.first()
    }

    pub fn last(&self) -> Option<&Fix> {
        self.stretches.last()?.last()
    }

    pub fn fixes(&self) -> impl Iterator<Item = &Fix> {
        self.stretches.iter().flatten()
    }
}

fn stretches_of(segment: &TrackSegment, rules: &GameRules) -> Vec<Stretch> {
    let fixes = usable_fixes(segment, rules.runs.max_accuracy_meters);
    let fixes = without_outliers(fixes, rules.anti_cheat.jump_kmh);
    let max_gap_ms = rules.anti_cheat.max_gap_seconds * MS_PER_SECOND;
    fixes
        .chunk_by(|from, to| {
            to.at_ms - from.at_ms <= max_gap_ms && leg_kmh(from, to) <= rules.anti_cheat.jump_kmh
        })
        .filter(|stretch| stretch.len() > 1)
        .map(<[Fix]>::to_vec)
        .collect()
}

fn usable_fixes(segment: &TrackSegment, max_accuracy_meters: f64) -> Vec<Fix> {
    let mut fixes: Vec<Fix> = Vec::with_capacity(segment.points.len());
    for point in &segment.points {
        let is_later = fixes
            .last()
            .is_none_or(|last| point.recorded_at_ms > last.at_ms);
        if is_later && is_usable(point, max_accuracy_meters) {
            fixes.extend(to_fix(point));
        }
    }
    fixes
}

fn is_usable(point: &TrackPoint, max_accuracy_meters: f64) -> bool {
    !point.is_mock
        && point
            .accuracy_meters
            .is_some_and(|accuracy| (0.0..=max_accuracy_meters).contains(&accuracy))
}

fn to_fix(point: &TrackPoint) -> Option<Fix> {
    Some(Fix {
        at_ms: point.recorded_at_ms,
        position: LatLng::new(point.latitude, point.longitude).ok()?,
        steps_per_minute: point.steps_per_minute,
        speed_kmh: point
            .speed_meters_per_second
            .map(|speed| speed_kmh(speed, MS_PER_SECOND)),
    })
}

fn leg_kmh(from: &Fix, to: &Fix) -> f64 {
    speed_kmh(from.position.distance_m(to.position), to.at_ms - from.at_ms)
}

fn without_outliers(fixes: Vec<Fix>, jump_kmh: f64) -> Vec<Fix> {
    let is_jump = |from: &Fix, to: &Fix| leg_kmh(from, to) > jump_kmh;
    let mut kept: Vec<Fix> = Vec::with_capacity(fixes.len());
    let mut upcoming = fixes.into_iter().peekable();
    while let Some(fix) = upcoming.next() {
        let is_outlier = match (kept.last(), upcoming.peek()) {
            (Some(previous), Some(next)) => {
                is_jump(previous, &fix) && is_jump(&fix, next) && !is_jump(previous, next)
            }
            _ => false,
        };
        if !is_outlier {
            kept.push(fix);
        }
    }
    kept
}

fn slow_enough_parts(stretch: &Stretch, max_kmh: f64) -> Vec<Stretch> {
    let mut parts: Vec<Stretch> = Vec::new();
    let mut is_connected = false;
    for (index, legs) in stretch.windows(2).enumerate() {
        if window_kmh(stretch, index) > max_kmh {
            is_connected = false;
            continue;
        }
        match parts.last_mut().filter(|_| is_connected) {
            Some(part) => part.push(legs[1].clone()),
            None => parts.push(legs.to_vec()),
        }
        is_connected = true;
    }
    parts
}

fn window_kmh(stretch: &[Fix], leg: usize) -> f64 {
    let (mut first, mut last) = (leg, leg + 1);
    while stretch[last].at_ms - stretch[first].at_ms < SPEED_WINDOW_MS {
        let can_go_back = first > 0;
        let can_go_on = last + 1 < stretch.len();
        if !can_go_back && !can_go_on {
            break;
        }
        first -= usize::from(can_go_back);
        last += usize::from(can_go_on);
    }
    leg_kmh(&stretch[first], &stretch[last])
}

fn total_distance(stretches: &[Stretch]) -> f64 {
    stretches.iter().map(|stretch| distance(stretch)).sum()
}

fn distance(stretch: &[Fix]) -> f64 {
    let Some(mut anchor) = stretch.first().map(|fix| fix.position) else {
        return 0.0;
    };
    let mut meters = 0.0;
    for fix in stretch {
        let moved = anchor.distance_m(fix.position);
        if moved >= MIN_MOVEMENT_METERS {
            meters += moved;
            anchor = fix.position;
        }
    }
    meters
}

fn duration_ms(stretch: &[Fix]) -> i64 {
    match (stretch.first(), stretch.last()) {
        (Some(first), Some(last)) => last.at_ms - first.at_ms,
        _ => 0,
    }
}
