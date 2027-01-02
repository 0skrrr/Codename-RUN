use super::api_error::ApiError;
use codename_run_api_contract::ErrorCode;
use h3o::{CellIndex, LatLng};
use sqlx::postgres::types::{PgBox, PgPoint};

const METERS_PER_LATITUDE_DEGREE: f64 = 111_200.0;
const SMALLEST_COSINE: f64 = 0.01;

pub fn position_at(latitude: f64, longitude: f64) -> Result<LatLng, ApiError> {
    let is_on_earth = (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude);
    LatLng::new(latitude, longitude)
        .ok()
        .filter(|_| is_on_earth)
        .ok_or(ApiError(ErrorCode::InvalidRequest))
}

pub fn to_point(position: LatLng) -> PgPoint {
    PgPoint {
        x: position.lng(),
        y: position.lat(),
    }
}

pub fn from_point(point: &PgPoint) -> Result<LatLng, ApiError> {
    LatLng::new(point.y, point.x).map_err(ApiError::unavailable)
}

pub fn box_around(center: LatLng, meters: f64) -> PgBox {
    let latitude_change = meters / METERS_PER_LATITUDE_DEGREE;
    let cosine = center.lat_radians().cos().max(SMALLEST_COSINE);
    let longitude_change = latitude_change / cosine;
    PgBox {
        upper_right_x: center.lng() + longitude_change,
        upper_right_y: center.lat() + latitude_change,
        lower_left_x: center.lng() - longitude_change,
        lower_left_y: center.lat() - latitude_change,
    }
}

pub fn moved(from: LatLng, meters_east: f64, meters_north: f64) -> Result<LatLng, ApiError> {
    let cosine = from.lat_radians().cos().max(SMALLEST_COSINE);
    position_at(
        from.lat() + meters_north / METERS_PER_LATITUDE_DEGREE,
        from.lng() + meters_east / METERS_PER_LATITUDE_DEGREE / cosine,
    )
}

pub fn hex_to_number(hex: CellIndex) -> Result<i64, ApiError> {
    i64::try_from(u64::from(hex)).map_err(ApiError::unavailable)
}

pub fn hex_from_number(number: i64) -> Result<CellIndex, ApiError> {
    let bits = u64::try_from(number).map_err(ApiError::unavailable)?;
    CellIndex::try_from(bits).map_err(ApiError::unavailable)
}

pub fn hex_from_text(text: &str) -> Result<CellIndex, ApiError> {
    text.parse::<CellIndex>()
        .ok()
        .filter(|hex| hex.resolution() == codename_run_game_rules::HEX_RESOLUTION)
        .ok_or(ApiError(ErrorCode::HexNotFound))
}

pub fn center_of(hex: CellIndex) -> LatLng {
    LatLng::from(hex)
}
