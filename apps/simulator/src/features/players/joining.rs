use super::{
    Today,
    errands::{create_account, link_watch, set_private_zone},
    player::Player,
};
use crate::features::world::Call;
use axum::http::Method;
use codename_run_api_contract::{PLAYERS_PATH, RegisteredPlayer, Secret};

pub async fn join(today: Today<'_>, player: &mut Player) {
    let call = Call::new(Method::POST, "register", PLAYERS_PATH).by(&player.app());
    let Ok(registered) = today.world.web.ask::<RegisteredPlayer>(call).await else {
        return;
    };
    player.id = registered.player_id;
    player.token = Secret(registered.token);
    player.is_playing = true;
    if player.persona.has_account {
        create_account(today, player).await;
    }
    if player.persona.has_private_zone {
        set_private_zone(today, player).await;
    }
    if player.persona.has_watch {
        link_watch(today, player).await;
    }
}
