#![allow(clippy::unwrap_used)]

use codename_run_simulator::features::{
    report::{Texts, write_report},
    scenarios::{Changes, Cheat, load},
    simulation::{Options, VariantResult, play_variant},
    streets::Town,
};
use serde_json::json;
use std::{env, fs};

async fn played() -> (VariantResult, String) {
    let changes = Changes {
        options: vec![("days".to_owned(), json!(2))],
        ..Changes::default()
    };
    let scenario = load("smoke", &changes).unwrap();
    let town = Town::zlin().unwrap();
    let options = Options {
        database_url: env::var("DATABASE_URL").unwrap(),
        keeps_database: false,
        is_quiet: true,
    };
    let result = play_variant(&scenario, &scenario.variants[0], &town, &options)
        .await
        .unwrap();
    let folder = env::temp_dir().join(format!("simulation-{}", uuid::Uuid::new_v4()));
    let texts = Texts::load("cs").unwrap();
    let variants = [result];
    let page = write_report(&folder, &scenario, &town, &variants, &texts).unwrap();
    let html = fs::read_to_string(page).unwrap();
    fs::remove_dir_all(folder).unwrap();
    let [result] = variants;
    (result, html)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_small_town_plays_without_problems_and_gets_a_report() {
    let (result, html) = played().await;

    assert_eq!(result.problems, [], "the server broke a rule of the game");
    assert_eq!(result.days.len(), 2);
    assert!(result.days[1].owned_hexes > 0);
    for finding in &result.honest {
        assert_eq!(finding.counted, finding.runs, "{}", finding.persona);
    }
    for cheat in [Cheat::MockedLocation, Cheat::DrivesCar] {
        let finding = result.cheats.iter().find(|finding| finding.cheat == cheat);
        let finding = finding.unwrap();
        assert!(finding.runs > 0);
        assert_eq!(finding.rejected, finding.runs, "{cheat:?}");
    }
    assert!(html.contains("lang=\"cs\""));
    assert!(!html.contains("{{"));
}
