use super::call;
use crate::features::{
    players::{Today, player::Player},
    world::Call,
};
use axum::http::Method;
use codename_run_api_contract::{
    ACCOUNT_NAME_PATH, ACCOUNT_PASSWORD_PATH, ACCOUNT_PATH, ACCOUNT_RECOVERY_PATH, ChangeName,
    ChangePassword, CreatedAccount, Credentials, DeleteAccount, ErrorCode, HOLIDAY_PATH, Holiday,
    RecoverAccount, RecoveredAccount, Secret, StartHoliday,
};

const MAX_KIND_LENGTH: usize = 14;
const HOLIDAY_DAYS: [f64; 2] = [2.0, 10.0];

fn new_password(player: &mut Player) -> Secret {
    Secret(player.dice.uuid().simple().to_string())
}

pub async fn create_account(today: Today<'_>, player: &mut Player) {
    if player.name.is_some() {
        return;
    }
    let kind: String = player.persona_name.chars().take(MAX_KIND_LENGTH).collect();
    let name = format!("{kind} {}", player.index + 1);
    let password = new_password(player);
    let wanted = Credentials {
        name: name.clone(),
        password: password.clone(),
    };
    let request = call(player, Method::POST, "create account", ACCOUNT_PATH).json(&wanted);
    if let Ok(created) = today.world.web.ask::<CreatedAccount>(request).await {
        player.name = Some(name);
        player.password = password;
        player.recovery_code = Some(created.recovery_code);
    }
}

pub async fn change_name(today: Today<'_>, player: &mut Player) {
    if player.name.is_none() {
        return;
    }
    let name = format!("Běžec {}-{}", player.index + 1, player.dice.index(1000));
    let wanted = ChangeName { name: name.clone() };
    let request = call(player, Method::PUT, "change name", ACCOUNT_NAME_PATH).json(&wanted);
    if today.world.web.ask::<()>(request).await.is_ok() {
        player.name = Some(name);
    }
}

pub async fn change_password(today: Today<'_>, player: &mut Player) {
    if player.name.is_none() {
        return;
    }
    let password = new_password(player);
    let wanted = ChangePassword {
        current_password: player.password.clone(),
        new_password: password.clone(),
    };
    let request = call(
        player,
        Method::PUT,
        "change password",
        ACCOUNT_PASSWORD_PATH,
    )
    .json(&wanted)
    .may_refuse(&[ErrorCode::TooManyAttempts]);
    if today.world.web.ask::<()>(request).await.is_ok() {
        player.password = password;
        player.watch = None;
    }
}

pub async fn recover_account(today: Today<'_>, player: &mut Player) {
    let (Some(name), Some(recovery_code)) = (player.name.clone(), player.recovery_code.clone())
    else {
        return;
    };
    let password = new_password(player);
    let wanted = RecoverAccount {
        name,
        recovery_code,
        new_password: password.clone(),
    };
    let request = Call::new(Method::POST, "recover account", ACCOUNT_RECOVERY_PATH)
        .by(&player.app())
        .json(&wanted)
        .may_refuse(&[ErrorCode::TooManyAttempts]);
    if let Ok(recovered) = today.world.web.ask::<RecoveredAccount>(request).await {
        player.token = recovered.token;
        player.recovery_code = Some(recovered.recovery_code);
        player.password = password;
        player.watch = None;
    }
}

pub async fn delete_account(today: Today<'_>, player: &mut Player) {
    let wanted = DeleteAccount {
        password: player.name.as_ref().map(|_| player.password.clone()),
    };
    let request = call(player, Method::DELETE, "delete account", ACCOUNT_PATH)
        .json(&wanted)
        .may_refuse(&[ErrorCode::TooManyAttempts]);
    if today.world.web.ask::<()>(request).await.is_ok() {
        player.is_playing = false;
        player.has_left = true;
    }
}

pub async fn start_holiday(today: Today<'_>, player: &mut Player) {
    let wanted = StartHoliday {
        days: player.dice.between(HOLIDAY_DAYS) as i64,
    };
    let request = call(player, Method::POST, "start holiday", HOLIDAY_PATH)
        .json(&wanted)
        .may_refuse(&[
            ErrorCode::TooEarly,
            ErrorCode::NoHolidayLeft,
            ErrorCode::FeatureDisabled,
        ]);
    let _ = today.world.web.ask::<Holiday>(request).await;
}

pub async fn end_holiday(today: Today<'_>, player: &mut Player) {
    let request = call(player, Method::DELETE, "end holiday", HOLIDAY_PATH);
    let _ = today.world.web.ask::<()>(request).await;
}
