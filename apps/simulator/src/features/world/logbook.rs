use serde::Serialize;
use std::{
    collections::BTreeMap,
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU32, Ordering},
    },
};

const MAX_KEPT_PROBLEMS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProblemKind {
    ServerFailed,
    UnexpectedAnswer,
    BrokenRule,
    SecurityHole,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub day: u32,
    pub kind: ProblemKind,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Speed {
    pub request: String,
    pub count: usize,
    pub refused: usize,
    pub failed: usize,
    pub middle_ms: f64,
    pub slowest_five_percent_ms: f64,
    pub slowest_ms: f64,
}

#[derive(Default)]
struct Timings {
    milliseconds: Vec<f64>,
    refused: usize,
    failed: usize,
}

#[derive(Default)]
pub struct Logbook {
    day: AtomicU32,
    timings: Mutex<BTreeMap<String, Timings>>,
    problems: Mutex<(usize, Vec<Problem>)>,
}

impl Logbook {
    pub fn start_day(&self, day: u32) {
        self.day.store(day, Ordering::Relaxed);
    }

    pub fn answered(&self, request: &str, status: u16, milliseconds: f64) {
        let mut timings = lock(&self.timings);
        let timing = timings.entry(request.to_owned()).or_default();
        timing.milliseconds.push(milliseconds);
        timing.refused += usize::from((400..500).contains(&status));
        timing.failed += usize::from(status >= 500);
    }

    pub fn report(&self, kind: ProblemKind, detail: impl Into<String>) {
        let mut problems = lock(&self.problems);
        problems.0 += 1;
        if problems.1.len() < MAX_KEPT_PROBLEMS {
            problems.1.push(Problem {
                day: self.day.load(Ordering::Relaxed),
                kind,
                detail: detail.into(),
            });
        }
    }

    pub fn problem_count(&self) -> usize {
        lock(&self.problems).0
    }

    pub fn problems(&self) -> Vec<Problem> {
        lock(&self.problems).1.clone()
    }

    pub fn speeds(&self) -> Vec<Speed> {
        lock(&self.timings)
            .iter()
            .map(|(request, timing)| speed_of(request, timing))
            .collect()
    }

    pub fn slowest_five_percent_ms(&self) -> f64 {
        let mut all: Vec<f64> = lock(&self.timings)
            .values()
            .flat_map(|timing| timing.milliseconds.iter().copied())
            .collect();
        all.sort_by(f64::total_cmp);
        at_share(&all, 0.95)
    }
}

fn speed_of(request: &str, timing: &Timings) -> Speed {
    let mut sorted = timing.milliseconds.clone();
    sorted.sort_by(f64::total_cmp);
    Speed {
        request: request.to_owned(),
        count: sorted.len(),
        refused: timing.refused,
        failed: timing.failed,
        middle_ms: at_share(&sorted, 0.5),
        slowest_five_percent_ms: at_share(&sorted, 0.95),
        slowest_ms: at_share(&sorted, 1.0),
    }
}

fn at_share(sorted: &[f64], share: f64) -> f64 {
    let last = sorted.len().saturating_sub(1);
    sorted
        .get((last as f64 * share).round() as usize)
        .copied()
        .unwrap_or(0.0)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
