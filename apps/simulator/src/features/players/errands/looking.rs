use super::call;
use crate::{
    features::{
        players::{
            Today,
            player::Player,
            view::{map_query, places_around, territory_call},
        },
        world::{Call, ProblemKind},
    },
    shared::geo::hex_of,
};
use axum::http::Method;
use codename_run_api_contract::{
    ErrorCode, FinishedRun, HexDetail, ME_PATH, Me, REPORTS_PATH, RUNS_PATH, ReportPlayer,
    ReportReason, RunList, STANDINGS_PATH, Standings, TERRITORY_RESOLUTIONS, TRADE_PATH, Territory,
    Trade, hex_path, run_path,
};
use serde_json::Value;

const VIEW_DEGREES: [f64; 3] = [1.0, 0.3, 0.02];
const APP_CONFIG_PATH: &str = "/v1/app-config";

pub async fn look_at_map(today: Today<'_>, player: &mut Player) {
    let zoom = player.dice.index(TERRITORY_RESOLUTIONS.len());
    let home = today.town.network.position(player.home);
    let query = map_query(home, VIEW_DEGREES[zoom], TERRITORY_RESOLUTIONS[zoom]);
    let _ = today
        .world
        .web
        .ask::<Territory>(territory_call(player, &query))
        .await;
}

pub async fn look_at_hex(today: Today<'_>, player: &mut Player) {
    let node = today
        .town
        .random_home(today.scenario.town_radius_km * 1000.0, &mut player.dice);
    let hex = hex_of(today.town.network.position(node)).to_string();
    let request = call(player, Method::GET, "hex", hex_path(&hex));
    let _ = today.world.web.ask::<HexDetail>(request).await;
}

pub async fn look_at_places(today: Today<'_>, player: &mut Player) {
    let home = today.town.network.position(player.home);
    places_around(today, player, home).await;
}

pub async fn look_at_standings(today: Today<'_>, player: &mut Player) {
    let request = call(player, Method::GET, "standings", STANDINGS_PATH);
    let _ = today.world.web.ask::<Standings>(request).await;
}

pub async fn look_at_profile(today: Today<'_>, player: &mut Player) {
    let Ok(me) = today
        .world
        .web
        .ask::<Me>(call(player, Method::GET, "me", ME_PATH))
        .await
    else {
        return;
    };
    if me.player_id != player.id || me.name != player.name {
        let detail = format!("player {} got the profile of someone else", player.index);
        today.world.log.report(ProblemKind::SecurityHole, detail);
    }
}

pub async fn look_at_trade(today: Today<'_>, player: &mut Player) {
    let request = call(player, Method::GET, "trade", TRADE_PATH);
    let _ = today.world.web.ask::<Trade>(request).await;
}

pub async fn look_at_runs(today: Today<'_>, player: &mut Player) {
    let request = call(player, Method::GET, "run list", RUNS_PATH);
    let Ok(list) = today.world.web.ask::<RunList>(request).await else {
        return;
    };
    let kept = player.runs.iter().filter(|run| !run.is_deleted).count();
    let is_complete = list.next.is_some() || list.runs.len() == kept;
    if !is_complete {
        let detail = format!("{} runs listed, {kept} were uploaded", list.runs.len());
        today.world.log.report(ProblemKind::BrokenRule, detail);
    }
}

pub async fn look_at_app_config(today: Today<'_>) {
    let request = Call::new(Method::GET, "app config", APP_CONFIG_PATH);
    let _ = today.world.web.ask::<Value>(request).await;
}

pub async fn download_run(today: Today<'_>, player: &mut Player) {
    let Some(run) = player.dice.pick(&player.runs).cloned() else {
        return;
    };
    let request = call(player, Method::GET, "download run", run_path(run.run_id))
        .may_refuse(&[ErrorCode::RunNotFound, ErrorCode::RunDeleted]);
    let is_found = today.world.web.ask::<FinishedRun>(request).await.is_ok();
    if is_found == run.is_deleted {
        let detail = format!(
            "run {} deleted: {}, found: {is_found}",
            run.run_id, run.is_deleted
        );
        today.world.log.report(ProblemKind::BrokenRule, detail);
    }
}

pub async fn report_rival(today: Today<'_>, player: &mut Player) {
    let request = call(player, Method::GET, "standings", STANDINGS_PATH);
    let Ok(standings) = today.world.web.ask::<Standings>(request).await else {
        return;
    };
    let rivals: Vec<_> = standings
        .top
        .iter()
        .filter(|standing| !standing.player.is_me)
        .collect();
    let Some(rival) = player.dice.pick(&rivals) else {
        return;
    };
    let report = ReportPlayer {
        player_id: rival.player.player_id,
        reason: ReportReason::Cheating,
    };
    let request = call(player, Method::POST, "report player", REPORTS_PATH)
        .json(&report)
        .may_refuse(&[ErrorCode::TooManyAttempts, ErrorCode::PlayerNotFound]);
    let _ = today.world.web.ask::<()>(request).await;
}
