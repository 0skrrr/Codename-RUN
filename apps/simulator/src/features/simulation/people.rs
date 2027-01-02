use crate::{
    features::{
        players::Player,
        scenarios::{Persona, Scenario},
        streets::Town,
    },
    shared::{geo::METERS_PER_KM, random::Dice},
};
use codename_run_api_contract::{Client, PlayerId, Secret};
use semver::Version;
use std::collections::VecDeque;

pub fn create_players(scenario: &Scenario, town: &Town) -> Vec<Player> {
    let version = Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version::new(0, 0, 1));
    let mut players: Vec<Player> = Vec::new();
    for group in &scenario.population {
        let Some(persona) = &group.resolved else {
            continue;
        };
        for place in 0..group.count as usize {
            let index = players.len();
            let mut player = player(scenario, town, index, &group.persona, persona, &version);
            player.joins_on_day = group.joins_on_day;
            player.leaves_on_day = group.leaves_on_day;
            if persona.runs_with_friend && place % 2 == 1 {
                player.friend = Some(index - 1);
                player.home = players[index - 1].home;
            }
            players.push(player);
        }
    }
    players
}

fn player(
    scenario: &Scenario,
    town: &Town,
    index: usize,
    persona_name: &str,
    persona: &Persona,
    version: &Version,
) -> Player {
    let mut dice = Dice::new(scenario.seed, ("player", index));
    Player {
        index,
        persona_name: persona_name.chars().take(14).collect(),
        persona: persona.clone(),
        joins_on_day: 0,
        leaves_on_day: None,
        home: town.random_home(scenario.town_radius_km * METERS_PER_KM, &mut dice),
        dice,
        friend: None,
        id: PlayerId::nil(),
        token: Secret(String::new()),
        client: Client {
            platform: persona.platform,
            version: version.clone(),
        },
        name: None,
        password: Secret(String::new()),
        recovery_code: None,
        zone: None,
        watch: None,
        base: None,
        usual_path: None,
        recordings: VecDeque::new(),
        runs: Vec::new(),
        is_playing: false,
        has_left: false,
    }
}
