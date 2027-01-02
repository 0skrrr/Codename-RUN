#![allow(clippy::unwrap_used)]

use codename_run_live_settings::{
    AppConfig, Catalog, LiveSettings, Look, ProblemCode, SettingsDocument, TextCatalog, WatchConfig,
};
use serde::Deserialize;
use serde_json::{Value, json};

const MAX_WATCH_CONFIG_BYTES: usize = 4096;
const TEXT_WITH_PLACEHOLDER: &str = "client.version";

fn document(value: Value) -> SettingsDocument {
    serde_json::from_value(value).unwrap()
}

fn problem_codes(value: Value) -> Vec<(String, ProblemCode)> {
    document(value)
        .problems(
            &Catalog::built_in().unwrap(),
            &TextCatalog::built_in().unwrap(),
        )
        .into_iter()
        .map(|problem| (problem.key, problem.code))
        .collect()
}

#[test]
fn built_in_values_have_no_problems() {
    assert_eq!(problem_codes(json!({})), []);
}

#[test]
fn every_ready_made_look_can_be_published() {
    for look in Look::built_in().unwrap() {
        assert_eq!(
            problem_codes(json!({"settings": look.settings})),
            [],
            "{}",
            look.id
        );
    }
}

#[test]
fn refuses_values_that_do_not_fit() {
    let cases = [
        (
            "theme.light.ui.nothing",
            json!("#ffffff"),
            ProblemCode::UnknownKey,
        ),
        (
            "theme.light.ui.cornerRadius",
            json!(33),
            ProblemCode::OutOfRange,
        ),
        (
            "theme.light.ui.cornerRadius",
            json!(1.5),
            ProblemCode::WrongType,
        ),
        (
            "theme.light.ui.line",
            json!("red"),
            ProblemCode::InvalidColor,
        ),
        ("theme.mode", json!("sepia"), ProblemCode::NotAnOption),
        (
            "theme.dark.map.rivals.colors",
            json!(["#ffffff"]),
            ProblemCode::WrongLength,
        ),
        ("app.brand.name", json!("  "), ProblemCode::WrongLength),
        (
            "app.brand.name",
            json!("Run\nRUN"),
            ProblemCode::InvalidCharacters,
        ),
        (
            "app.brand.tagline",
            json!({"en": "Run"}),
            ProblemCode::WrongType,
        ),
        (
            "app.switches.showStandings",
            json!("yes"),
            ProblemCode::WrongType,
        ),
    ];
    for (key, value, code) in cases {
        let problems = problem_codes(json!({"settings": {key: value}}));
        assert_eq!(problems, [(key.to_owned(), code)]);
    }
}

#[test]
fn refuses_text_that_is_hard_to_read() {
    let problems = problem_codes(json!({"settings": {"theme.light.ui.onAccent": "#c23a0d"}}));

    assert_eq!(
        problems,
        [(
            "theme.light.ui.onAccent".to_owned(),
            ProblemCode::LowContrast
        )]
    );
}

#[test]
fn refuses_reversed_sizes_and_messages_without_text() {
    let problems = problem_codes(json!({"settings": {
        "theme.dark.map.trade.minSize": 0.95,
        "app.maintenance.isOn": true,
        "app.maintenance.text": {"en": "Back soon", "cs": ""}
    }}));

    assert_eq!(
        problems,
        [
            (
                "theme.dark.map.trade.minSize".to_owned(),
                ProblemCode::MinimumAboveMaximum
            ),
            ("app.maintenance.text".to_owned(), ProblemCode::MissingText),
        ]
    );
}

#[test]
fn changed_texts_keep_their_placeholders() {
    let with_text = |text: &str| json!({"texts": {"en": {TEXT_WITH_PLACEHOLDER: text}}});

    assert_eq!(problem_codes(with_text("Release {version}")), []);
    assert_eq!(
        problem_codes(with_text("Release")),
        [(
            format!("en:{TEXT_WITH_PLACEHOLDER}"),
            ProblemCode::PlaceholdersDiffer
        )]
    );
    assert_eq!(
        problem_codes(json!({"texts": {"en": {"lab.title": "Lab"}}})),
        [("en:lab.title".to_owned(), ProblemCode::UnknownKey)]
    );
}

#[test]
fn a_stored_value_that_no_longer_fits_falls_back_to_the_default() {
    let catalog = Catalog::built_in().unwrap();
    let stored = document(json!({"settings": {
        "theme.mode": "sepia", "removed.key": 1, "theme.light.ui.cornerRadius": 4
    }}));
    let settings = LiveSettings::new(&catalog, &stored);

    assert_eq!(settings.value("theme.mode"), "auto");
    assert_eq!(settings.value("theme.light.ui.cornerRadius"), 4);
}

#[test]
fn a_feature_reads_its_section_as_a_type() {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Announcement {
        is_shown: bool,
        until_ms: Option<i64>,
    }
    let settings = LiveSettings::new(&Catalog::built_in().unwrap(), &SettingsDocument::default());
    let announcement: Announcement = settings.section("app.announcement").unwrap();

    assert!(!announcement.is_shown);
    assert_eq!(announcement.until_ms, None);
}

#[test]
fn an_app_repairs_only_the_broken_values_of_a_config() {
    let catalog = Catalog::built_in().unwrap();
    let texts = TextCatalog::built_in().unwrap();
    let received: AppConfig = serde_json::from_value(json!({
        "formatVersion": 1,
        "revision": 7,
        "fromTheFuture": true,
        "theme": {"mode": "dark", "light": {"ui": {"accent": "nonsense"}}}
    }))
    .unwrap();
    let repaired = received.with_unusable_values_replaced(&catalog, &texts);
    let built_in = AppConfig::built_in(&catalog, &texts);

    assert_eq!(repaired.revision, 7);
    assert_eq!(repaired.theme["mode"], "dark");
    assert_eq!(repaired.theme["light"], built_in.theme["light"]);
    assert_eq!(repaired.app, built_in.app);
}

#[test]
fn the_watch_config_stays_small_at_its_largest() {
    let longest_text = "ž".repeat(280);
    let stored = document(json!({"settings": {
        "app.maintenance.isOn": true,
        "app.maintenance.text": {"en": longest_text, "cs": longest_text}
    }}));
    let settings = LiveSettings::new(&Catalog::built_in().unwrap(), &stored);
    let config = WatchConfig::new(1, &settings);

    assert!(config.is_maintenance_on);
    assert_eq!(config.colors.len(), 9);
    assert!(serde_json::to_vec(&config).unwrap().len() <= MAX_WATCH_CONFIG_BYTES);
}
