use super::{Today, player::Player};
use crate::features::world::Call;
use axum::http::Method;
use codename_run_api_contract::{
    HEX_RESOLUTION, PLACES_PATH, Places, PlacesQuery, TERRITORY_PATH, Territory, TerritoryQuery,
};
use h3o::{CellIndex, LatLng};
use std::collections::HashMap;

const VIEW_DEGREES: f64 = 0.06;

#[derive(Default)]
pub struct MapView {
    pub hexes: HashMap<CellIndex, SeenHex>,
}

#[derive(Debug, Clone, Copy)]
pub struct SeenHex {
    pub is_mine: bool,
    pub strength_percent: i32,
}

pub fn map_query(center: LatLng, degrees: f64, resolution: u8) -> TerritoryQuery {
    TerritoryQuery {
        west: center.lng() - degrees,
        south: center.lat() - degrees,
        east: center.lng() + degrees,
        north: center.lat() + degrees,
        resolution,
    }
}

pub fn territory_call<'a>(player: &'a Player, query: &TerritoryQuery) -> Call<'a> {
    let path = format!(
        "{TERRITORY_PATH}?west={}&south={}&east={}&north={}&resolution={}",
        query.west, query.south, query.east, query.north, query.resolution
    );
    Call::new(Method::GET, "map", path).from(&player.token.0, &player.app())
}

pub async fn map_around(today: Today<'_>, player: &Player, center: LatLng) -> MapView {
    let query = map_query(center, VIEW_DEGREES, HEX_RESOLUTION);
    let call = territory_call(player, &query);
    let Ok(territory) = today.world.web.ask::<Territory>(call).await else {
        return MapView::default();
    };
    let hexes = territory
        .owners
        .iter()
        .flat_map(|owner| owner.hexes.iter().map(|hex| (owner.owner.is_me, hex)))
        .filter_map(|(is_mine, hex)| {
            let seen = SeenHex {
                is_mine,
                strength_percent: hex.1,
            };
            Some((hex.0.parse().ok()?, seen))
        })
        .collect();
    MapView { hexes }
}

pub async fn places_around(today: Today<'_>, player: &Player, center: LatLng) -> Option<Places> {
    let query = map_query(center, VIEW_DEGREES, HEX_RESOLUTION);
    let query = PlacesQuery {
        west: query.west,
        south: query.south,
        east: query.east,
        north: query.north,
    };
    let path = format!(
        "{PLACES_PATH}?west={}&south={}&east={}&north={}",
        query.west, query.south, query.east, query.north
    );
    let call = Call::new(Method::GET, "places", path).from(&player.token.0, &player.app());
    today.world.web.ask(call).await.ok()
}
