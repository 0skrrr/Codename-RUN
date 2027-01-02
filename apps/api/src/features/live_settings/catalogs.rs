use crate::shared::api_error::ApiError;
use codename_run_live_settings::{Catalog, CatalogError, Look, TextCatalog};
use std::sync::LazyLock;

static SETTINGS: LazyLock<Result<Catalog, CatalogError>> = LazyLock::new(Catalog::built_in);
static TEXTS: LazyLock<Result<TextCatalog, serde_json::Error>> =
    LazyLock::new(TextCatalog::built_in);

static LOOKS: LazyLock<Result<Vec<Look>, serde_json::Error>> = LazyLock::new(Look::built_in);

pub fn looks() -> Result<&'static [Look], ApiError> {
    LOOKS
        .as_ref()
        .map(Vec::as_slice)
        .map_err(ApiError::unavailable)
}

pub fn setting_catalog() -> Result<&'static Catalog, ApiError> {
    SETTINGS.as_ref().map_err(ApiError::unavailable)
}

pub fn text_catalog() -> Result<&'static TextCatalog, ApiError> {
    TEXTS.as_ref().map_err(ApiError::unavailable)
}
