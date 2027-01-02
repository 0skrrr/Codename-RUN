use super::{
    Today,
    player::Player,
    view::{MapView, map_around, places_around},
};
use crate::{
    features::{scenarios::Strategy, streets::NodeId},
    shared::geo::{METERS_PER_KM, hex_of},
};
use codename_run_api_contract::{Places, RunKind};
use h3o::{CellIndex, LatLng};
use std::collections::HashSet;

const CONSIDERED_ROUTES: usize = 5;
const TRADE_METERS: [f64; 2] = [1100.0, 6000.0];
const FREE_HEX_VALUE: f64 = 0.3;

pub struct Trip {
    pub path: Vec<LatLng>,
    pub kind: RunKind,
}

fn territory_trip(path: Vec<LatLng>) -> Trip {
    Trip {
        path,
        kind: RunKind::Territory,
    }
}

pub async fn plan_trip(today: Today<'_>, player: &mut Player) -> Trip {
    let meters = player.dice.between(player.persona.distance_km) * METERS_PER_KM;
    let home = today.town.network.position(player.home);
    match player.persona.strategy {
        Strategy::Habit => {
            let path = match player.usual_path.take() {
                Some(path) => path,
                None => today.town.round_trip(player.home, meters, &mut player.dice),
            };
            player.usual_path = Some(path.clone());
            territory_trip(path)
        }
        Strategy::Trade => match trade_trip(today, player, home).await {
            Some(trip) => trip,
            None => best_round_trip(today, player, home, meters).await,
        },
        Strategy::VisitPoints => match trip_past_a_point(today, player, home).await {
            Some(trip) => trip,
            None => best_round_trip(today, player, home, meters).await,
        },
        Strategy::Explore | Strategy::Attack | Strategy::Defend => {
            best_round_trip(today, player, home, meters).await
        }
    }
}

async fn best_round_trip(today: Today<'_>, player: &mut Player, home: LatLng, meters: f64) -> Trip {
    let view = map_around(today, player, home).await;
    let strategy = player.persona.strategy;
    let mut best = (f64::NEG_INFINITY, Vec::new());
    for _ in 0..CONSIDERED_ROUTES {
        let path = today.town.round_trip(player.home, meters, &mut player.dice);
        let value = value_of(&path, &view, strategy);
        if value > best.0 {
            best = (value, path);
        }
    }
    territory_trip(best.1)
}

fn value_of(path: &[LatLng], view: &MapView, strategy: Strategy) -> f64 {
    let hexes: HashSet<CellIndex> = path.iter().map(|position| hex_of(*position)).collect();
    hexes
        .iter()
        .map(|hex| match (view.hexes.get(hex), strategy) {
            (None, Strategy::Defend | Strategy::Attack) => FREE_HEX_VALUE,
            (None, _) => 1.0,
            (Some(seen), Strategy::Defend) if seen.is_mine => {
                100.0 / f64::from(seen.strength_percent.max(1))
            }
            (Some(seen), Strategy::Attack) if !seen.is_mine => 1.0,
            (Some(seen), Strategy::Explore) if !seen.is_mine => FREE_HEX_VALUE,
            _ => 0.0,
        })
        .sum::<f64>()
        / hexes.len().max(1) as f64
}

async fn trade_trip(today: Today<'_>, player: &mut Player, home: LatLng) -> Option<Trip> {
    let base = LatLng::from(player.base?);
    let places = places_around(today, player, home).await?;
    let mut goals = destinations(&places);
    goals.retain(|goal| {
        let meters = base.distance_m(*goal);
        (TRADE_METERS[0]..=TRADE_METERS[1]).contains(&meters)
    });
    goals.sort_by(|one, other| base.distance_m(*one).total_cmp(&base.distance_m(*other)));
    goals.truncate(2);
    let goal = *player.dice.pick(&goals)?;
    let network = &today.town.network;
    let stops: [NodeId; 2] = [network.nearest(base), network.nearest(goal)];
    Some(Trip {
        path: today.town.trip(&stops),
        kind: RunKind::TradeRoute,
    })
}

fn destinations(places: &Places) -> Vec<LatLng> {
    let points = places
        .strategic_points
        .iter()
        .filter_map(|point| LatLng::new(point.latitude, point.longitude).ok());
    let bases = places
        .bases
        .iter()
        .filter(|base| !base.owner.is_me)
        .filter_map(|base| base.hex.parse::<CellIndex>().ok())
        .map(LatLng::from);
    points.chain(bases).collect()
}

async fn trip_past_a_point(today: Today<'_>, player: &mut Player, home: LatLng) -> Option<Trip> {
    let places = places_around(today, player, home).await?;
    let point = player.dice.pick(&places.strategic_points)?;
    let goal = LatLng::new(point.latitude, point.longitude).ok()?;
    let node = today.town.network.nearest(goal);
    let path = today.town.trip(&[player.home, node, player.home]);
    Some(territory_trip(path))
}
