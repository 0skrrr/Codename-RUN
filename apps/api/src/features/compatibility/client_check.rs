use super::MinimumVersions;
use crate::shared::api_error::ApiError;
use axum::{
    Router,
    extract::{Request, State},
    http::HeaderMap,
    middleware::{self, Next},
    response::Response,
};
use codename_run_api_contract::{
    CLIENT_HEADER, Client, CompatibilityQuery, CompatibilityStatus, ErrorCode,
};
use std::sync::Arc;

pub fn for_supported_clients(routes: Router, minimum_versions: Arc<MinimumVersions>) -> Router {
    routes.route_layer(middleware::from_fn_with_state(
        minimum_versions,
        refuse_old_clients,
    ))
}

async fn refuse_old_clients(
    State(minimum_versions): State<Arc<MinimumVersions>>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let is_supported = client_of(request.headers()).is_some_and(|client| {
        let query = CompatibilityQuery {
            platform: client.platform,
            version: client.version,
        };
        minimum_versions.check(&query).status == CompatibilityStatus::Supported
    });
    if !is_supported {
        return Err(ApiError(ErrorCode::UpdateRequired));
    }
    Ok(next.run(request).await)
}

fn client_of(headers: &HeaderMap) -> Option<Client> {
    headers.get(CLIENT_HEADER)?.to_str().ok()?.parse().ok()
}
