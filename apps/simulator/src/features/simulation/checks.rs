use super::evening::{Observer, Snapshot};
use crate::features::{
    players::{Player, Today},
    scenarios::Cheat,
    world::{Call, ProblemKind},
};
use axum::http::Method;
use codename_run_api_contract::{ErrorCode, ME_PATH, Me, STANDINGS_PATH, Standings};
use futures_util::{StreamExt, stream};
use h3o::{CellIndex, LatLng};
use serde::Deserialize;
use std::collections::HashSet;

const APP_CONFIG_PATH: &str = "/v1/app-config";
const PERCENT_PER_STEP: i32 = 100;
const GOODS_PER_SCORE: i64 = 100;

#[derive(Deserialize)]
struct AppConfig {
    rules: PublicRules,
}

#[derive(Deserialize)]
struct PublicRules {
    hexes: HexRules,
    score: ScoreRules,
    trade: TradeRules,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HexRules {
    max_strength: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScoreRules {
    per_hex: i64,
    per_point: i64,
    per_hundred_goods: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TradeRules {
    storage_limit: i64,
}

pub async fn check_evening(
    today: Today<'_>,
    observer: &Observer,
    players: &[Player],
    snapshot: &Snapshot,
) {
    let web = &today.world.web;
    let config = Call::new(Method::GET, "app config", APP_CONFIG_PATH);
    let Ok(AppConfig { rules }) = web.ask(config).await else {
        return;
    };
    check_map(today, snapshot, rules.hexes.max_strength);
    check_private_zones(today, players, snapshot);
    check_standings(today, observer, &rules.score).await;
    let limit = today.scenario.concurrency;
    stream::iter(players.iter().filter(|player| player.is_playing))
        .for_each_concurrent(limit, |player| {
            check_player(today, player, snapshot, &rules)
        })
        .await;
}

fn broken(today: Today<'_>, detail: String) {
    today.world.log.report(ProblemKind::BrokenRule, detail);
}

fn check_map(today: Today<'_>, snapshot: &Snapshot, max_strength: i32) {
    let mut seen = HashSet::new();
    for (hex, owner, strength) in &snapshot.0 {
        if !seen.insert(hex) {
            broken(today, format!("hex {hex} has two owners"));
        }
        if !(1..=max_strength * PERCENT_PER_STEP).contains(strength) {
            broken(
                today,
                format!("hex {hex} of player {owner} has strength {strength}"),
            );
        }
    }
}

fn check_private_zones(today: Today<'_>, players: &[Player], snapshot: &Snapshot) {
    for (hex, owner, _) in &snapshot.0 {
        let (Some((center, radius)), Ok(cell)) = (players[*owner].zone, hex.parse::<CellIndex>())
        else {
            continue;
        };
        if LatLng::from(cell).distance_m(center) < radius {
            let detail = format!("hex {hex} shows land inside the private zone of player {owner}");
            today.world.log.report(ProblemKind::SecurityHole, detail);
        }
    }
}

async fn check_standings(today: Today<'_>, observer: &Observer, rules: &ScoreRules) {
    let call = Call::new(Method::GET, "standings", STANDINGS_PATH)
        .from(&observer.token.0, &observer.client);
    let Ok(standings) = today.world.web.ask::<Standings>(call).await else {
        return;
    };
    let mut previous = i64::MAX;
    for standing in &standings.top {
        let score = standing.hexes * rules.per_hex
            + standing.strategic_points * rules.per_point
            + standing.delivered_goods / GOODS_PER_SCORE * rules.per_hundred_goods;
        if score != standing.score {
            let number = standing.player.number;
            broken(
                today,
                format!("player {number} has score {}, not {score}", standing.score),
            );
        }
        if standing.score > previous {
            broken(today, format!("rank {} is out of order", standing.rank));
        }
        previous = standing.score;
    }
}

async fn check_player(today: Today<'_>, player: &Player, snapshot: &Snapshot, rules: &PublicRules) {
    let call = Call::new(Method::GET, "me", ME_PATH)
        .from(&player.token.0, &player.app())
        .may_refuse(&[ErrorCode::TooManyAttempts]);
    let Ok(me) = today.world.web.ask::<Me>(call).await else {
        return;
    };
    let on_map = snapshot
        .0
        .iter()
        .filter(|(_, owner, _)| *owner == player.index)
        .count() as i64;
    let stays_in_town = !player.persona.cheats.contains(&Cheat::JumpsToOtherTown);
    if me.hexes != on_map && stays_in_town {
        broken(
            today,
            format!(
                "player {} has {} hexes, {on_map} on the map",
                player.index, me.hexes
            ),
        );
    }
    if !(0..=rules.trade.storage_limit).contains(&me.goods) {
        broken(
            today,
            format!("player {} has {} goods", player.index, me.goods),
        );
    }
}
