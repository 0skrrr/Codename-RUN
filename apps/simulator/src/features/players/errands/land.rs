use super::call;
use crate::features::{
    players::{Today, player::Player, view::map_around},
    world::ProblemKind,
};
use axum::http::Method;
use codename_run_api_contract::{
    BASE_PATH, ErrorCode, PRIVATE_ZONE_PATH, PlaceBase, PrivateZone, SHIPMENTS_PATH, SendShipment,
    Shipment, TRADE_PATH, Trade, run_path, trade_route_path,
};
use h3o::{CellIndex, LatLng};

const ZONE_METERS: [f64; 2] = [200.0, 400.0];

pub async fn delete_run(today: Today<'_>, player: &mut Player) {
    let count = player.runs.len();
    if count == 0 {
        return;
    }
    let place = player.dice.index(count);
    let run_id = player.runs[place].run_id;
    let request = call(player, Method::DELETE, "delete run", run_path(run_id))
        .may_refuse(&[ErrorCode::RunNotFound, ErrorCode::RunDeleted]);
    if today.world.web.ask::<()>(request).await.is_ok() {
        player.runs[place].is_deleted = true;
    }
}

pub async fn place_base(today: Today<'_>, player: &mut Player) {
    if player.base.is_some() {
        return;
    }
    let home = today.town.network.position(player.home);
    let view = map_around(today, player, home).await;
    let nearest = view
        .hexes
        .iter()
        .filter(|(_, seen)| seen.is_mine)
        .map(|(hex, _)| *hex)
        .min_by(|one, other| {
            let gap = |hex: &CellIndex| LatLng::from(*hex).distance_m(home);
            gap(one).total_cmp(&gap(other)).then_with(|| one.cmp(other))
        });
    let Some(hex) = nearest else {
        return;
    };
    let wanted = PlaceBase {
        hex: hex.to_string(),
    };
    let request = call(player, Method::PUT, "place base", BASE_PATH)
        .json(&wanted)
        .may_refuse(&[
            ErrorCode::TooFewHexes,
            ErrorCode::TooEarly,
            ErrorCode::InPrivateZone,
            ErrorCode::FeatureDisabled,
            ErrorCode::NotYourHex,
        ]);
    if today.world.web.ask::<()>(request).await.is_ok() {
        player.base = Some(hex);
    }
}

pub async fn send_goods(today: Today<'_>, player: &mut Player) {
    let request = call(player, Method::GET, "trade", TRADE_PATH);
    let Ok(trade) = today.world.web.ask::<Trade>(request).await else {
        return;
    };
    let best = trade
        .routes
        .iter()
        .max_by_key(|route| route.free_capacity_today);
    let Some(route) = best else {
        return;
    };
    let amount = route.free_capacity_today.min(trade.goods);
    let wanted = SendShipment {
        route_id: route.route_id,
        amount,
    };
    let request = call(player, Method::POST, "send goods", SHIPMENTS_PATH)
        .json(&wanted)
        .may_refuse(&[
            ErrorCode::ShipmentTooSmall,
            ErrorCode::NotEnoughGoods,
            ErrorCode::OverCapacity,
            ErrorCode::FeatureDisabled,
            ErrorCode::BaseNeeded,
            ErrorCode::RouteNotFound,
        ]);
    if let Ok(shipment) = today.world.web.ask::<Shipment>(request).await
        && shipment.amount != amount
    {
        let detail = format!("sent {amount} goods, {} left", shipment.amount);
        today.world.log.report(ProblemKind::BrokenRule, detail);
    }
}

pub async fn close_trade_route(today: Today<'_>, player: &mut Player) {
    let request = call(player, Method::GET, "trade", TRADE_PATH);
    let Ok(trade) = today.world.web.ask::<Trade>(request).await else {
        return;
    };
    let Some(route) = player.dice.pick(&trade.routes) else {
        return;
    };
    let path = trade_route_path(route.route_id);
    let request = call(player, Method::DELETE, "close trade route", path)
        .may_refuse(&[ErrorCode::RouteNotFound]);
    let _ = today.world.web.ask::<()>(request).await;
}

pub async fn set_private_zone(today: Today<'_>, player: &mut Player) {
    let home = today.town.network.position(player.home);
    let wanted = PrivateZone {
        latitude: home.lat(),
        longitude: home.lng(),
        radius_meters: player.dice.between(ZONE_METERS).round(),
    };
    let request = call(player, Method::PUT, "set private zone", PRIVATE_ZONE_PATH)
        .json(&wanted)
        .may_refuse(&[
            ErrorCode::InPrivateZone,
            ErrorCode::TooManyAttempts,
            ErrorCode::InvalidRequest,
        ]);
    let Ok(zone) = today.world.web.ask::<PrivateZone>(request).await else {
        return;
    };
    let Ok(center) = LatLng::new(zone.latitude, zone.longitude) else {
        return;
    };
    if center.distance_m(home) > zone.radius_meters {
        let detail = "a private zone does not cover the home it was made for";
        today.world.log.report(ProblemKind::SecurityHole, detail);
    }
    player.zone = Some((center, zone.radius_meters));
}

pub async fn remove_private_zone(today: Today<'_>, player: &mut Player) {
    let request = call(
        player,
        Method::DELETE,
        "remove private zone",
        PRIVATE_ZONE_PATH,
    );
    if today.world.web.ask::<()>(request).await.is_ok() {
        player.zone = None;
    }
}
