use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    InvalidRequest,
    MapAreaNotFound,
    Unauthorized,
    RunNotFound,
    RunConflict,
    RunDeleted,
    RunTooLarge,
    RunPartsMissing,
    PlayerStorageFull,
    UpdateRequired,
    InvalidName,
    NameTaken,
    WeakPassword,
    WrongCredentials,
    TooManyAttempts,
    AccountExists,
    AccountNeeded,
    PlayerNotFound,
    LinkExpired,
    AreaTooLarge,
    HexNotFound,
    NotYourHex,
    TooFewHexes,
    TooEarly,
    InPrivateZone,
    FeatureDisabled,
    BaseNeeded,
    RouteNotFound,
    NotEnoughGoods,
    OverCapacity,
    ShipmentTooSmall,
    NoHolidayLeft,
    AlreadyDecided,
    PointNotFound,
    Unavailable,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorResponse {
    pub code: ErrorCode,
}
