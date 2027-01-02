use super::{
    Today,
    errands::weighted_pick,
    player::Player,
    view::{map_query, territory_call},
};
use crate::{
    features::{
        scenarios::MischiefKind,
        world::{Call, ProblemKind},
    },
    shared::random::Dice,
};
use axum::http::{Method, StatusCode};
use codename_run_api_contract::{
    ACCOUNT_NAME_PATH, BASE_PATH, CLIENT_HEADER, ChangeName, Credentials, FinishedRun,
    HEX_RESOLUTION, ME_PATH, PlaceBase, REPORTS_PATH, ReportPlayer, ReportReason, SESSIONS_PATH,
    SHIPMENTS_PATH, Secret, SendShipment, run_path,
};

const ADMIN_RUNS_PATH: &str = "/v1/admin/held-runs?offset=0";
const HUGE_AREA_DEGREES: f64 = 5.0;
const FAKE_TOKEN_BYTES: usize = 64;

pub async fn cause_mischief(today: Today<'_>, players: &[Player], turn: usize) {
    let mut dice = today.dice("mischief", turn);
    let active: Vec<&Player> = players.iter().filter(|player| player.is_playing).collect();
    let Some(kind) = weighted_pick(&today.scenario.mischief, &mut dice) else {
        return;
    };
    let (Some(attacker), Some(victim)) = (dice.pick(&active), dice.pick(&active)) else {
        return;
    };
    if attacker.index == victim.index {
        return;
    }
    let Some((call, allowed)) = attempt(today, kind, attacker, victim, &mut dice) else {
        return;
    };
    let Ok(answer) = today.world.web.send(&call).await else {
        let detail = format!("{kind:?}: no answer");
        today.world.log.report(ProblemKind::ServerFailed, detail);
        return;
    };
    if !allowed.contains(&answer.status) {
        let detail = format!("{kind:?}: {} {:?}", answer.status, answer.code());
        let problem = if answer.status.is_server_error() {
            ProblemKind::ServerFailed
        } else {
            ProblemKind::SecurityHole
        };
        today.world.log.report(problem, detail);
    }
}

type Attempt<'a> = (Call<'a>, &'static [StatusCode]);

const BAD_REQUEST: &[StatusCode] = &[StatusCode::BAD_REQUEST, StatusCode::UNPROCESSABLE_ENTITY];
const NO_ACCESS: &[StatusCode] = &[StatusCode::UNAUTHORIZED];
const NOT_FOUND: &[StatusCode] = &[StatusCode::NOT_FOUND];
const TOO_OLD: &[StatusCode] = &[StatusCode::UPGRADE_REQUIRED];
const HIDDEN_DELETION: &[StatusCode] = &[StatusCode::NOT_FOUND, StatusCode::NO_CONTENT];
const NOT_YOURS: &[StatusCode] = &[StatusCode::FORBIDDEN];
const WRONG_PASSWORD: &[StatusCode] = &[StatusCode::UNAUTHORIZED, StatusCode::TOO_MANY_REQUESTS];
const NOT_ALLOWED_NAME: &[StatusCode] = &[StatusCode::CONFLICT];

fn attempt<'a>(
    today: Today<'_>,
    kind: MischiefKind,
    attacker: &'a Player,
    victim: &Player,
    dice: &mut Dice,
) -> Option<Attempt<'a>> {
    let app = attacker.app();
    let token = attacker.token.0.as_str();
    let mine = |method, path: String| Call::new(method, "mischief", path).from(token, &app);
    let home = today.town.network.position(attacker.home);
    Some(match kind {
        MischiefKind::NoToken => (
            Call::new(Method::GET, "mischief", ME_PATH).by(&app),
            NO_ACCESS,
        ),
        MischiefKind::InventedToken => {
            let invented = "a".repeat(FAKE_TOKEN_BYTES);
            let call = Call::new(Method::GET, "mischief", ME_PATH)
                .by(&app)
                .header("authorization", format!("Bearer {invented}"));
            (call, NO_ACCESS)
        }
        MischiefKind::OldApp => (
            Call::new(Method::GET, "mischief", ME_PATH)
                .header(CLIENT_HEADER, "android/0.0.0")
                .header("authorization", format!("Bearer {token}")),
            TOO_OLD,
        ),
        MischiefKind::ReadRunOfOther => {
            let run = dice.pick(&victim.runs)?;
            (mine(Method::GET, run_path(run.run_id)), NOT_FOUND)
        }
        MischiefKind::DeleteRunOfOther => {
            let run = dice.pick(&victim.runs)?;
            (mine(Method::DELETE, run_path(run.run_id)), HIDDEN_DELETION)
        }
        MischiefKind::WatchOpensAccount => {
            let watch = attacker.watch.as_ref()?;
            let call = Call::new(Method::GET, "mischief", ME_PATH).from(&watch.token.0, &app);
            (call, NO_ACCESS)
        }
        MischiefKind::GarbageRun => {
            let garbage = b"{\"formatVersion\": 1, \"segments\": [[[".to_vec();
            let call = mine(Method::PUT, run_path(dice.uuid())).bytes(garbage);
            (call, BAD_REQUEST)
        }
        MischiefKind::RunOffTheEarth => {
            let mut run = example_run(attacker)?;
            run.segments.first_mut()?.points.first_mut()?.latitude = 123.0;
            (
                mine(Method::PUT, run_path(dice.uuid())).json(&run),
                BAD_REQUEST,
            )
        }
        MischiefKind::HugeMapArea => {
            let query = map_query(home, HUGE_AREA_DEGREES, HEX_RESOLUTION);
            (territory_call(attacker, &query), BAD_REQUEST)
        }
        MischiefKind::NegativeShipment => {
            let wanted = SendShipment {
                route_id: dice.uuid(),
                amount: -1000,
            };
            let call = mine(Method::POST, SHIPMENTS_PATH.to_owned()).json(&wanted);
            (call, BAD_REQUEST)
        }
        MischiefKind::BaseOnForeignHex => {
            let hex = victim.base?.to_string();
            let call = mine(Method::PUT, BASE_PATH.to_owned()).json(&PlaceBase { hex });
            (call, NOT_YOURS)
        }
        MischiefKind::GuessPassword => {
            let wanted = Credentials {
                name: victim.name.clone()?,
                password: Secret("correct horse battery".to_owned()),
            };
            let call = Call::new(Method::POST, "mischief", SESSIONS_PATH)
                .by(&app)
                .json(&wanted);
            (call, WRONG_PASSWORD)
        }
        MischiefKind::TakeName => {
            let wanted = ChangeName {
                name: victim.name.clone()?,
            };
            let call = mine(Method::PUT, ACCOUNT_NAME_PATH.to_owned()).json(&wanted);
            (call, NOT_ALLOWED_NAME)
        }
        MischiefKind::ReportSelf => {
            let report = ReportPlayer {
                player_id: attacker.id,
                reason: ReportReason::Cheating,
            };
            let call = mine(Method::POST, REPORTS_PATH.to_owned()).json(&report);
            (call, BAD_REQUEST)
        }
        MischiefKind::OpenAdminPanel => (mine(Method::GET, ADMIN_RUNS_PATH.to_owned()), NO_ACCESS),
    })
}

fn example_run(player: &Player) -> Option<FinishedRun> {
    player.recordings.back().map(|run| run.as_ref().clone())
}
