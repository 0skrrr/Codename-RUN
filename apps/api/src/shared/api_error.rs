use axum::{
    Json,
    extract::rejection::{BytesRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use codename_run_api_contract::{ErrorCode, ErrorResponse};
use std::fmt::Display;

#[derive(Debug)]
pub struct ApiError(pub ErrorCode);

impl ApiError {
    pub fn unavailable(cause: impl Display) -> Self {
        eprintln!("Storage is unavailable: {cause}");
        Self(ErrorCode::Unavailable)
    }

    fn status(&self) -> StatusCode {
        match self.0 {
            ErrorCode::InvalidRequest
            | ErrorCode::InvalidName
            | ErrorCode::WeakPassword
            | ErrorCode::AreaTooLarge
            | ErrorCode::ShipmentTooSmall => StatusCode::BAD_REQUEST,
            ErrorCode::Unauthorized | ErrorCode::WrongCredentials => StatusCode::UNAUTHORIZED,
            ErrorCode::PlayerStorageFull
            | ErrorCode::NotYourHex
            | ErrorCode::FeatureDisabled
            | ErrorCode::InPrivateZone => StatusCode::FORBIDDEN,
            ErrorCode::RunNotFound
            | ErrorCode::MapAreaNotFound
            | ErrorCode::PlayerNotFound
            | ErrorCode::HexNotFound
            | ErrorCode::RouteNotFound
            | ErrorCode::PointNotFound => StatusCode::NOT_FOUND,
            ErrorCode::RunConflict
            | ErrorCode::RunPartsMissing
            | ErrorCode::NameTaken
            | ErrorCode::AccountExists
            | ErrorCode::AccountNeeded
            | ErrorCode::TooFewHexes
            | ErrorCode::TooEarly
            | ErrorCode::BaseNeeded
            | ErrorCode::NotEnoughGoods
            | ErrorCode::OverCapacity
            | ErrorCode::NoHolidayLeft
            | ErrorCode::AlreadyDecided => StatusCode::CONFLICT,
            ErrorCode::RunDeleted | ErrorCode::LinkExpired => StatusCode::GONE,
            ErrorCode::RunTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ErrorCode::UpdateRequired => StatusCode::UPGRADE_REQUIRED,
            ErrorCode::TooManyAttempts => StatusCode::TOO_MANY_REQUESTS,
            ErrorCode::Unavailable | ErrorCode::Unknown => StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status(), Json(ErrorResponse { code: self.0 })).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::unavailable(error)
    }
}

impl From<PathRejection> for ApiError {
    fn from(_: PathRejection) -> Self {
        Self(ErrorCode::InvalidRequest)
    }
}

impl From<QueryRejection> for ApiError {
    fn from(_: QueryRejection) -> Self {
        Self(ErrorCode::InvalidRequest)
    }
}

impl From<BytesRejection> for ApiError {
    fn from(rejection: BytesRejection) -> Self {
        if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            Self(ErrorCode::RunTooLarge)
        } else {
            Self(ErrorCode::InvalidRequest)
        }
    }
}
