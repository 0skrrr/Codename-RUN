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
            ErrorCode::InvalidRequest => StatusCode::BAD_REQUEST,
            ErrorCode::Unauthorized => StatusCode::UNAUTHORIZED,
            ErrorCode::RunNotFound | ErrorCode::MapAreaNotFound => StatusCode::NOT_FOUND,
            ErrorCode::RunConflict => StatusCode::CONFLICT,
            ErrorCode::RunDeleted => StatusCode::GONE,
            ErrorCode::RunTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ErrorCode::PlayerStorageFull => StatusCode::FORBIDDEN,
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
