mod accounts;
mod devices;
mod land;
mod looking;

pub use accounts::create_account;
pub use devices::link_watch;
pub use land::set_private_zone;

use super::{Today, player::Player};
use crate::{
    features::{scenarios::ErrandKind, world::Call},
    shared::random::Dice,
};
use axum::http::Method;
use std::collections::BTreeMap;

pub async fn run_errands(today: Today<'_>, player: &mut Player) {
    let mut left = today.scenario.errands_per_player_per_day;
    while player.is_playing && player.dice.share() < left {
        left -= 1.0;
        if let Some(errand) = weighted_pick(&today.scenario.errands, &mut player.dice) {
            run_errand(today, player, errand).await;
        }
    }
}

pub fn weighted_pick<T: Copy>(weights: &BTreeMap<T, f64>, dice: &mut Dice) -> Option<T> {
    let mut left = dice.share() * weights.values().sum::<f64>();
    weights
        .iter()
        .find(|(_, weight)| {
            left -= **weight;
            left < 0.0
        })
        .map(|(kind, _)| *kind)
}

fn call<'a>(
    player: &'a Player,
    method: Method,
    label: &'static str,
    path: impl Into<String>,
) -> Call<'a> {
    Call::new(method, label, path).from(&player.token.0, &player.app())
}

async fn run_errand(today: Today<'_>, player: &mut Player, errand: ErrandKind) {
    match errand {
        ErrandKind::LookAtMap => looking::look_at_map(today, player).await,
        ErrandKind::LookAtHex => looking::look_at_hex(today, player).await,
        ErrandKind::LookAtPlaces => looking::look_at_places(today, player).await,
        ErrandKind::LookAtStandings => looking::look_at_standings(today, player).await,
        ErrandKind::LookAtProfile => looking::look_at_profile(today, player).await,
        ErrandKind::LookAtTrade => looking::look_at_trade(today, player).await,
        ErrandKind::LookAtRuns => looking::look_at_runs(today, player).await,
        ErrandKind::LookAtAppConfig => looking::look_at_app_config(today).await,
        ErrandKind::DownloadRun => looking::download_run(today, player).await,
        ErrandKind::DeleteRun => land::delete_run(today, player).await,
        ErrandKind::PlaceBase => land::place_base(today, player).await,
        ErrandKind::SendGoods => land::send_goods(today, player).await,
        ErrandKind::CloseTradeRoute => land::close_trade_route(today, player).await,
        ErrandKind::SetPrivateZone => set_private_zone(today, player).await,
        ErrandKind::RemovePrivateZone => land::remove_private_zone(today, player).await,
        ErrandKind::CreateAccount => create_account(today, player).await,
        ErrandKind::ChangeName => accounts::change_name(today, player).await,
        ErrandKind::ChangePassword => accounts::change_password(today, player).await,
        ErrandKind::RecoverAccount => accounts::recover_account(today, player).await,
        ErrandKind::DeleteAccount => accounts::delete_account(today, player).await,
        ErrandKind::UseSecondPhone => devices::use_second_phone(today, player).await,
        ErrandKind::SignOutAndIn => devices::sign_out_and_in(today, player).await,
        ErrandKind::LinkWatch => link_watch(today, player).await,
        ErrandKind::UnlinkWatch => devices::unlink_watch(today, player).await,
        ErrandKind::StartHoliday => accounts::start_holiday(today, player).await,
        ErrandKind::EndHoliday => accounts::end_holiday(today, player).await,
        ErrandKind::ReportRival => looking::report_rival(today, player).await,
    }
}
