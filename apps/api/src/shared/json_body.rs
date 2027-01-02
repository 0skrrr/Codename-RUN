use super::api_error::ApiError;
use axum::{
    Json,
    extract::{FromRequest, Request},
};
use codename_run_api_contract::ErrorCode;
use serde::de::DeserializeOwned;

pub struct JsonBody<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for JsonBody<T> {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        Json::from_request(request, state)
            .await
            .map(|Json(body)| Self(body))
            .map_err(|_| ApiError(ErrorCode::InvalidRequest))
    }
}
