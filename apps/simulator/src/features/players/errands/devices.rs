use super::call;
use crate::features::{
    players::{
        Today,
        player::{Player, Watch},
    },
    world::{Call, ProblemKind},
};
use axum::http::Method;
use codename_run_api_contract::{
    CLAIM_WATCH_LINK_PATH, CONFIRM_WATCH_LINK_PATH, ClaimWatchLink, ConfirmWatchLink, Credentials,
    ErrorCode, LinkedWatch, SESSIONS_PATH, SignedIn, WATCH_LINKS_PATH, WATCHES_PATH, WatchLink,
    WatchList, watch_path,
};

async fn sign_in(today: Today<'_>, player: &Player) -> Option<SignedIn> {
    let wanted = Credentials {
        name: player.name.clone()?,
        password: player.password.clone(),
    };
    let request = Call::new(Method::POST, "sign in", SESSIONS_PATH)
        .by(&player.app())
        .json(&wanted)
        .may_refuse(&[ErrorCode::TooManyAttempts]);
    let signed_in: SignedIn = today.world.web.ask(request).await.ok()?;
    if signed_in.player_id != player.id {
        let detail = format!("player {} signed in as someone else", player.index);
        today.world.log.report(ProblemKind::SecurityHole, detail);
    }
    Some(signed_in)
}

pub async fn use_second_phone(today: Today<'_>, player: &mut Player) {
    if let Some(signed_in) = sign_in(today, player).await {
        player.token = signed_in.token;
    }
}

pub async fn sign_out_and_in(today: Today<'_>, player: &mut Player) {
    let Some(signed_in) = sign_in(today, player).await else {
        return;
    };
    let old_token = std::mem::replace(&mut player.token, signed_in.token);
    let request =
        Call::new(Method::DELETE, "sign out", SESSIONS_PATH).from(&old_token.0, &player.app());
    if today.world.web.ask::<()>(request).await.is_err() {
        return;
    }
    let request = Call::new(Method::GET, "signed out phone", WATCHES_PATH)
        .from(&old_token.0, &player.app())
        .may_refuse(&[ErrorCode::Unauthorized]);
    if today.world.web.ask::<WatchList>(request).await.is_ok() {
        let detail = "a phone still works after signing out";
        today.world.log.report(ProblemKind::SecurityHole, detail);
    }
}

pub async fn link_watch(today: Today<'_>, player: &mut Player) {
    if player.watch.is_some() {
        return;
    }
    let web = &today.world.web;
    let app = player.app();
    let starting = Call::new(Method::POST, "link watch", WATCH_LINKS_PATH)
        .by(&app)
        .may_refuse(&[ErrorCode::TooManyAttempts]);
    let Ok(link) = web.ask::<WatchLink>(starting).await else {
        return;
    };
    let confirmation = ConfirmWatchLink { code: link.code };
    let confirming = call(
        player,
        Method::POST,
        "confirm watch",
        CONFIRM_WATCH_LINK_PATH,
    )
    .json(&confirmation)
    .may_refuse(&[ErrorCode::TooManyAttempts]);
    if web.ask::<()>(confirming).await.is_err() {
        return;
    }
    let claim = ClaimWatchLink {
        link_secret: link.link_secret,
    };
    let claiming = Call::new(Method::POST, "claim watch", CLAIM_WATCH_LINK_PATH)
        .by(&app)
        .json(&claim);
    let Ok(linked) = web.ask::<LinkedWatch>(claiming).await else {
        return;
    };
    let listing = call(player, Method::GET, "watches", WATCHES_PATH);
    let Ok(list) = web.ask::<WatchList>(listing).await else {
        return;
    };
    player.watch = list.watches.first().map(|watch| Watch {
        id: watch.watch_id,
        token: linked.token,
    });
}

pub async fn unlink_watch(today: Today<'_>, player: &mut Player) {
    let Some(watch) = player.watch.take() else {
        return;
    };
    let request = call(player, Method::DELETE, "unlink watch", watch_path(watch.id));
    let _ = today.world.web.ask::<()>(request).await;
}
