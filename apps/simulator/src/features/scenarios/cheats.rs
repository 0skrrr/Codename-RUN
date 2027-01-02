use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Cheat {
    MockedLocation,
    DrivesCar,
    DrivesSlowly,
    TakesBus,
    RidesBikeAsRun,
    RidesElectricBike,
    RepeatsOwnRecording,
    ReplaysOwnRecording,
    CopiesRival,
    SharesRecording,
    DrawsRoute,
    JumpsToOtherTown,
    ChangesClock,
    UploadsOldRun,
    UploadsFutureRun,
    ImitatesRunner,
}

impl Cheat {
    pub fn needs_other_player(self) -> bool {
        matches!(self, Self::CopiesRival | Self::SharesRecording)
    }
}
