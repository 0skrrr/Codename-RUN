use crate::features::{
    players::{Player, Today, UploadedRun, map_query},
    streets::Town,
    world::{Call, World},
};
use codename_run_api_contract::{
    Client, HEX_RESOLUTION, PLAYERS_PATH, Platform, PlayerId, RegisteredPlayer, RunStatus, Secret,
    TERRITORY_PATH, Territory,
};
use h3o::LatLng;
use reqwest::Method;
use semver::Version;
use serde::Serialize;
use std::{collections::HashMap, error::Error};

const VIEW_DEGREES: f64 = 0.124;
const COUNT_ECONOMY: &str = "
    SELECT (SELECT count(*) FROM bases), (SELECT count(*) FROM trade_routes),
        (SELECT count(*) FROM shipments),
        (SELECT coalesce(sum(delivered_goods), 0)::bigint FROM players),
        (SELECT count(*) FROM strategic_points WHERE owner_id IS NOT NULL)
";

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot(pub Vec<(String, usize, i32)>);

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DaySummary {
    pub day: u32,
    pub runs: usize,
    pub counted: usize,
    pub held: usize,
    pub rejected: usize,
    pub kilometers: f64,
    pub claimed: i64,
    pub looped: i64,
    pub taken: i64,
    pub strengthened: i64,
    pub weakened: i64,
    pub owned_hexes: usize,
    pub hexes_of_cheaters: usize,
    pub landowners: usize,
    pub top_player_percent: f64,
    pub bases: i64,
    pub trade_routes: i64,
    pub shipments: i64,
    pub delivered_goods: i64,
    pub held_points: i64,
}

impl DaySummary {
    pub fn line(&self, variant: &str, days: u32) -> String {
        format!(
            "{variant}: day {}/{days}, {} runs ({} held, {} rejected), {} hexes of {} players",
            self.day, self.runs, self.held, self.rejected, self.owned_hexes, self.landowners
        )
    }
}

pub struct Observer {
    pub token: Secret,
    pub client: Client,
    center: LatLng,
}

impl Observer {
    pub async fn arrive(world: &World, town: &Town) -> Result<Self, Box<dyn Error>> {
        let client = Client {
            platform: Platform::Linux,
            version: Version::parse(env!("CARGO_PKG_VERSION"))?,
        };
        let call = Call::new(Method::POST, "register", PLAYERS_PATH).by(&client);
        let registered: RegisteredPlayer = world
            .web
            .ask(call)
            .await
            .map_err(|refusal| format!("the observer could not register: {refusal:?}"))?;
        Ok(Self {
            token: Secret(registered.token),
            client,
            center: town.center(),
        })
    }

    pub async fn look(
        &self,
        today: Today<'_>,
        players: &[Player],
        runs: &[UploadedRun],
    ) -> Result<(DaySummary, Snapshot), Box<dyn Error>> {
        let snapshot = self.snapshot(today, players).await?;
        let mut summary = summarize(today.day + 1, runs);
        describe_land(&mut summary, &snapshot, players);
        let pool = today.world.database.pool();
        let economy: (i64, i64, i64, i64, i64) =
            sqlx::query_as(COUNT_ECONOMY).fetch_one(pool).await?;
        (
            summary.bases,
            summary.trade_routes,
            summary.shipments,
            summary.delivered_goods,
            summary.held_points,
        ) = economy;
        Ok((summary, snapshot))
    }

    async fn snapshot(
        &self,
        today: Today<'_>,
        players: &[Player],
    ) -> Result<Snapshot, Box<dyn Error>> {
        let query = map_query(self.center, VIEW_DEGREES, HEX_RESOLUTION);
        let path = format!(
            "{TERRITORY_PATH}?west={}&south={}&east={}&north={}&resolution={}",
            query.west, query.south, query.east, query.north, query.resolution
        );
        let call = Call::new(Method::GET, "whole map", path).from(&self.token.0, &self.client);
        let territory: Territory = today
            .world
            .web
            .ask(call)
            .await
            .map_err(|refusal| format!("the map could not be read: {refusal:?}"))?;
        let by_id: HashMap<PlayerId, usize> = players
            .iter()
            .map(|player| (player.id, player.index))
            .collect();
        let mut hexes = Vec::new();
        for owner in territory.owners {
            let index = *by_id
                .get(&owner.owner.player_id)
                .ok_or("a hex belongs to an unknown player")?;
            hexes.extend(owner.hexes.into_iter().map(|hex| (hex.0, index, hex.1)));
        }
        Ok(Snapshot(hexes))
    }
}

fn summarize(day: u32, runs: &[UploadedRun]) -> DaySummary {
    let with_status = |status: RunStatus| {
        runs.iter()
            .filter(|run| run.first_result.status == status)
            .count()
    };
    let total = |count: fn(&UploadedRun) -> i32| runs.iter().map(|run| i64::from(count(run))).sum();
    DaySummary {
        day,
        runs: runs.len(),
        counted: with_status(RunStatus::Counted),
        held: with_status(RunStatus::Held),
        rejected: with_status(RunStatus::Rejected),
        kilometers: runs
            .iter()
            .map(|run| run.first_result.distance_meters / 1000.0)
            .sum(),
        claimed: total(|run| run.first_result.claimed_hexes),
        looped: total(|run| run.first_result.loop_hexes),
        taken: total(|run| run.first_result.taken_hexes),
        strengthened: total(|run| run.first_result.strengthened_hexes),
        weakened: total(|run| run.first_result.weakened_hexes),
        ..DaySummary::default()
    }
}

fn describe_land(summary: &mut DaySummary, snapshot: &Snapshot, players: &[Player]) {
    let mut held = vec![0_usize; players.len()];
    for (_, owner, _) in &snapshot.0 {
        held[*owner] += 1;
    }
    let most = held.iter().copied().max().unwrap_or(0);
    summary.owned_hexes = snapshot.0.len();
    summary.landowners = held.iter().filter(|hexes| **hexes > 0).count();
    summary.hexes_of_cheaters = players
        .iter()
        .filter(|player| player.is_cheater())
        .map(|player| held[player.index])
        .sum();
    summary.top_player_percent = most as f64 / snapshot.0.len().max(1) as f64 * 100.0;
}
