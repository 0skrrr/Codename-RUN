pub mod map_area;

use crate::shared::{last_known::Fetched, problem::Problem, services::services};
use codename_run_api_contract::{
    BASE_PATH, HexDetail, PLACES_PATH, PlaceBase, Places, PlayerId, REPORTS_PATH, ReportPlayer,
    ReportReason, SHIPMENTS_PATH, STANDINGS_PATH, SendShipment, Standings, TERRITORY_PATH,
    TRADE_PATH, Territory, TerritoryQuery, Trade, hex_path,
};
use tauri::AppHandle;
use ureq::http::Method;
use uuid::Uuid;

const SAVED_TERRITORY: &str = "territory";
const SAVED_PLACES: &str = "places";
const SAVED_TRADE: &str = "trade";
pub const SAVED_RUNS: &str = "runs";
const SAVED_STANDINGS: &str = "standings";
pub const PERSONAL_DATA: [&str; 5] = [
    SAVED_TERRITORY,
    SAVED_PLACES,
    SAVED_TRADE,
    SAVED_STANDINGS,
    SAVED_RUNS,
];

#[tauri::command(async)]
pub fn territory(app: AppHandle, query: TerritoryQuery) -> Result<Fetched<Territory>, Problem> {
    let TerritoryQuery {
        west,
        south,
        east,
        north,
        resolution,
    } = query;
    let path = format!(
        "{TERRITORY_PATH}?west={west}&south={south}&east={east}&north={north}&resolution={resolution}"
    );
    let services = services(&app)?;
    services
        .last_known
        .fetch(&services.server, SAVED_TERRITORY, &path)
}

#[tauri::command(async)]
pub fn places(
    app: AppHandle,
    west: f64,
    south: f64,
    east: f64,
    north: f64,
) -> Result<Fetched<Places>, Problem> {
    let path = format!("{PLACES_PATH}?west={west}&south={south}&east={east}&north={north}");
    let services = services(&app)?;
    services
        .last_known
        .fetch(&services.server, SAVED_PLACES, &path)
}

#[tauri::command(async)]
pub fn hex_detail(app: AppHandle, hex: String) -> Result<HexDetail, Problem> {
    if !hex.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(Problem::Unexpected);
    }
    services(&app)?.server.get(&hex_path(&hex))
}

#[tauri::command(async)]
pub fn trade(app: AppHandle) -> Result<Fetched<Trade>, Problem> {
    let services = services(&app)?;
    services
        .last_known
        .fetch(&services.server, SAVED_TRADE, TRADE_PATH)
}

#[tauri::command(async)]
pub fn send_shipment(app: AppHandle, route_id: Uuid, amount: i64) -> Result<(), Problem> {
    services(&app)?.server.send(
        Method::POST,
        SHIPMENTS_PATH,
        &SendShipment { route_id, amount },
    )
}

#[tauri::command(async)]
pub fn place_base(app: AppHandle, hex: String) -> Result<(), Problem> {
    services(&app)?
        .server
        .send(Method::PUT, BASE_PATH, &PlaceBase { hex })
}

#[tauri::command(async)]
pub fn standings(app: AppHandle) -> Result<Fetched<Standings>, Problem> {
    let services = services(&app)?;
    services
        .last_known
        .fetch(&services.server, SAVED_STANDINGS, STANDINGS_PATH)
}

#[tauri::command(async)]
pub fn report_player(
    app: AppHandle,
    player_id: PlayerId,
    reason: ReportReason,
) -> Result<(), Problem> {
    services(&app)?.server.send(
        Method::POST,
        REPORTS_PATH,
        &ReportPlayer { player_id, reason },
    )
}
