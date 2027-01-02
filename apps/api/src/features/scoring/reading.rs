use crate::shared::api_error::ApiError;
use codename_run_api_contract::{FinishedRun, RunKind};
use codename_run_game_rules::{
    GameRules, Suspicion, TimedPath, Track, hexes_inside_loops, hexes_on_path, judge_recording,
    on_gps_time,
};
use h3o::CellIndex;
use sha2::{Digest, Sha256};
use tokio::task::spawn_blocking;

const FINGERPRINT_PRECISION: f64 = 100_000.0;

pub struct Recording {
    pub run: FinishedRun,
    pub track: Track,
    pub path: Vec<CellIndex>,
    pub inside: Vec<CellIndex>,
    pub suspicion: Suspicion,
    pub timed_path: TimedPath,
    pub fingerprint: Vec<u8>,
}

pub async fn read(stored: Vec<u8>, rules: GameRules) -> Result<Recording, ApiError> {
    spawn_blocking(move || analyse(&stored, &rules))
        .await
        .map_err(ApiError::unavailable)?
        .map_err(ApiError::unavailable)
}

fn analyse(stored: &[u8], rules: &GameRules) -> Result<Recording, serde_json::Error> {
    let run: FinishedRun = serde_json::from_slice(stored)?;
    let track = Track::read(&run, rules);
    let path = hexes_on_path(&track.counted_stretches);
    let inside = match run.kind.unwrap_or_default() {
        RunKind::Territory => hexes_inside_loops(&path, &track, &rules.loops),
        RunKind::TradeRoute => Vec::new(),
    };
    Ok(Recording {
        suspicion: judge_recording(&run, &track, rules),
        timed_path: TimedPath::of(&track),
        fingerprint: fingerprint(&track),
        run: on_gps_time(run),
        path,
        inside,
        track,
    })
}

fn fingerprint(track: &Track) -> Vec<u8> {
    let mut hash = Sha256::new();
    for fix in track.fixes() {
        for degrees in [fix.position.lat(), fix.position.lng()] {
            let rounded = (degrees * FINGERPRINT_PRECISION).round() as i64;
            hash.update(rounded.to_be_bytes());
        }
    }
    hash.finalize().to_vec()
}
