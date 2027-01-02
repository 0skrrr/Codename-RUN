mod players;
mod points;
mod reports;
mod runs;

use super::{
    AdminState,
    error::{AdminError, AdminErrorCode},
    log::{self, Action, Entry},
    note::Note,
    session::SignedInAdmin,
};
use crate::features::moderation;
use axum::{
    Router,
    extract::{
        Path, Query,
        rejection::{PathRejection, QueryRejection},
    },
    routing::{get, post, put},
};
use codename_run_api_contract::PlayerId;
use serde::Deserialize;
use sqlx::PgConnection;

pub fn routes() -> Router<AdminState> {
    let suspension = post(players::suspend).delete(players::restore);
    let player = get(players::read).delete(players::delete);
    let point = put(points::change).delete(points::remove);
    Router::new()
        .route("/held-runs", get(runs::list_held))
        .route("/held-runs/{player_id}/{run_id}", get(runs::read_held))
        .route(
            "/held-runs/{player_id}/{run_id}/decision",
            post(runs::decide),
        )
        .route("/players", get(players::search))
        .route("/players/{player_id}", player)
        .route("/players/{player_id}/suspension", suspension)
        .route("/players/{player_id}/name", put(players::rename))
        .route(
            "/players/{player_id}/password-reset",
            post(players::reset_password),
        )
        .route(
            "/players/{player_id}/runs/{run_id}/revocation",
            post(runs::revoke),
        )
        .route("/reports", get(reports::list))
        .route("/reports/{report_id}/closing", post(reports::close))
        .route("/strategic-points", get(points::list).post(points::add))
        .route("/strategic-points/{point_id}", point)
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ListQuery {
    #[serde(default)]
    offset: i64,
}

type PathInput<T> = Result<Path<T>, PathRejection>;
type QueryInput<T> = Result<Query<T>, QueryRejection>;

fn from_path<T>(path: PathInput<T>) -> Result<T, AdminError> {
    let Path(value) = path.map_err(|_| AdminErrorCode::InvalidRequest)?;
    Ok(value)
}

fn from_query<T>(query: QueryInput<T>) -> Result<T, AdminError> {
    let Query(value) = query.map_err(|_| AdminErrorCode::InvalidRequest)?;
    Ok(value)
}

async fn player_label(
    connection: &mut PgConnection,
    player_id: PlayerId,
) -> Result<String, AdminError> {
    let player = moderation::read_player(connection, player_id).await?.player;
    Ok(match player.name {
        Some(name) => format!("{name} (#{})", player.number),
        None => format!("#{}", player.number),
    })
}

async fn write_log(
    connection: &mut PgConnection,
    admin: &SignedInAdmin,
    action: Action,
    target: &str,
    note: &Note,
) -> Result<(), AdminError> {
    let entry = Entry {
        admin_name: &admin.name,
        action,
        target,
        note: note.as_text(),
    };
    Ok(log::write(connection, entry).await?)
}
