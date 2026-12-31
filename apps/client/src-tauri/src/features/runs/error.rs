use codename_run_recorder::StoreError;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RunError {
    NotSupported,
    LocationDenied,
    LocationOff,
    RecorderFailed,
    StorageFailed,
}

impl From<StoreError> for RunError {
    fn from(error: StoreError) -> Self {
        eprintln!("{error}");
        Self::StorageFailed
    }
}
