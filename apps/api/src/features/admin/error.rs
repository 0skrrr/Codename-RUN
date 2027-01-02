use crate::{features::live_settings::PublishError, shared::api_error::ApiError};
use axum::{
    Json,
    extract::{FromRequest, Request},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use codename_run_api_contract::ErrorCode;
use codename_run_live_settings::Problem;
use serde::{Serialize, de::DeserializeOwned};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AdminErrorCode {
    InvalidRequest,
    SignedOut,
    NotAllowed,
    SignInRefused,
    TooManyAttempts,
    InviteNotValid,
    PasswordTooWeak,
    CodeRefused,
    AdminExists,
    CannotRemoveYourself,
    NotFound,
    SettingsChanged,
    SettingsRefused,
    AlreadyDecided,
    NameTaken,
    InvalidName,
    AccountNeeded,
    Unavailable,
}

#[derive(Debug, Serialize)]
pub struct AdminError {
    code: AdminErrorCode,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    problems: Vec<Problem>,
}

impl AdminError {
    pub fn new(code: AdminErrorCode) -> Self {
        Self {
            code,
            problems: Vec::new(),
        }
    }

    fn status(&self) -> StatusCode {
        match self.code {
            AdminErrorCode::InvalidRequest
            | AdminErrorCode::InvalidName
            | AdminErrorCode::PasswordTooWeak => StatusCode::BAD_REQUEST,
            AdminErrorCode::SignedOut
            | AdminErrorCode::SignInRefused
            | AdminErrorCode::InviteNotValid
            | AdminErrorCode::CodeRefused => StatusCode::UNAUTHORIZED,
            AdminErrorCode::NotAllowed | AdminErrorCode::CannotRemoveYourself => {
                StatusCode::FORBIDDEN
            }
            AdminErrorCode::TooManyAttempts => StatusCode::TOO_MANY_REQUESTS,
            AdminErrorCode::NotFound => StatusCode::NOT_FOUND,
            AdminErrorCode::AdminExists
            | AdminErrorCode::SettingsChanged
            | AdminErrorCode::AlreadyDecided
            | AdminErrorCode::NameTaken
            | AdminErrorCode::AccountNeeded => StatusCode::CONFLICT,
            AdminErrorCode::SettingsRefused => StatusCode::UNPROCESSABLE_ENTITY,
            AdminErrorCode::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

impl IntoResponse for AdminError {
    fn into_response(self) -> Response {
        (self.status(), Json(self)).into_response()
    }
}

impl From<AdminErrorCode> for AdminError {
    fn from(code: AdminErrorCode) -> Self {
        Self::new(code)
    }
}

impl From<ApiError> for AdminError {
    fn from(ApiError(code): ApiError) -> Self {
        Self::new(match code {
            ErrorCode::InvalidRequest => AdminErrorCode::InvalidRequest,
            ErrorCode::RunNotFound | ErrorCode::PlayerNotFound | ErrorCode::PointNotFound => {
                AdminErrorCode::NotFound
            }
            ErrorCode::AlreadyDecided => AdminErrorCode::AlreadyDecided,
            ErrorCode::NameTaken => AdminErrorCode::NameTaken,
            ErrorCode::InvalidName => AdminErrorCode::InvalidName,
            ErrorCode::AccountNeeded => AdminErrorCode::AccountNeeded,
            _ => AdminErrorCode::Unavailable,
        })
    }
}

impl From<sqlx::Error> for AdminError {
    fn from(error: sqlx::Error) -> Self {
        ApiError::from(error).into()
    }
}

impl From<PublishError> for AdminError {
    fn from(error: PublishError) -> Self {
        match error {
            PublishError::ChangedMeanwhile => AdminErrorCode::SettingsChanged.into(),
            PublishError::Refused(problems) => Self {
                code: AdminErrorCode::SettingsRefused,
                problems,
            },
            PublishError::Failed(error) => error.into(),
        }
    }
}

pub struct Input<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Input<T> {
    type Rejection = AdminError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(input) = Json::from_request(request, state)
            .await
            .map_err(|_| AdminErrorCode::InvalidRequest)?;
        Ok(Self(input))
    }
}
