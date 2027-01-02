use clap::{Args, Parser, Subcommand};
use codename_run_simulator::features::{
    report::{Texts, goal_lines, write_report},
    scenarios::{Changes, built_in_scenarios, load, persona_catalog},
    simulation::{Options, VariantResult, play_variant},
    streets::{Town, pack_streets},
};
use futures_util::{StreamExt, TryStreamExt, stream};
use h3o::LatLng;
use serde_json::Value;
use std::{env, error::Error, fs, path::PathBuf, process::ExitCode};

const DATABASE_URL_VARIABLE: &str = "DATABASE_URL";
const VARIANTS_AT_ONCE: usize = 3;

#[derive(Parser)]
#[command(about = "Plays Codename RUN with simulated people on a server and database of its own")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Play a scenario and write a report")]
    Run(RunArguments),
    #[command(about = "List the ready-made scenarios")]
    Scenarios,
    #[command(about = "List the kinds of players, or show one in full")]
    Personas { name: Option<String> },
    #[command(about = "Show a scenario with every option it has")]
    Show(ScenarioArguments),
    #[command(about = "Turn a GeoJSON file of roads into a town to play in")]
    PackStreets(PackArguments),
}

#[derive(Args)]
struct ScenarioArguments {
    #[arg(help = "A ready-made scenario, or the path of a JSON file")]
    scenario: String,
    #[arg(long, help = "Scale the population to this many players")]
    players: Option<u32>,
    #[arg(long, help = "How many percent of the players cheat")]
    cheaters: Option<f64>,
    #[arg(long, help = "Simulated days")]
    days: Option<u32>,
    #[arg(long, help = "The same seed gives the same players and plans")]
    seed: Option<u64>,
    #[arg(long, help = "Requests at the same time")]
    concurrency: Option<usize>,
    #[arg(long = "option", value_name = "PATH=VALUE", value_parser = key_and_value,
        help = "Change any option, for example network.lostAnswerPercent=20")]
    options: Vec<(String, Value)>,
    #[arg(long = "setting", value_name = "KEY=VALUE", value_parser = key_and_value,
        help = "Change a live game setting, for example rules.hexes.maxStrength=5")]
    settings: Vec<(String, Value)>,
}

#[derive(Args)]
struct RunArguments {
    #[command(flatten)]
    scenario: ScenarioArguments,
    #[arg(
        long,
        default_value = "simulation-report",
        help = "Folder for the report"
    )]
    report: PathBuf,
    #[arg(long, default_value = "en", value_parser = ["en", "cs"], help = "Language of the report")]
    language: String,
    #[arg(
        long,
        help = "Leave the database of the simulation in place, to look into it"
    )]
    keep_database: bool,
    #[arg(
        long,
        default_value_t = VARIANTS_AT_ONCE,
        help = "Variants played at the same time. Use 1 when you measure speed"
    )]
    parallel: usize,
    #[arg(long, help = "Do not print every day")]
    quiet: bool,
}

#[derive(Args)]
struct PackArguments {
    roads: PathBuf,
    output: PathBuf,
    #[arg(long)]
    name: String,
    #[arg(long, allow_hyphen_values = true)]
    latitude: f64,
    #[arg(long, allow_hyphen_values = true)]
    longitude: f64,
    #[arg(long, default_value_t = 7.0)]
    radius_km: f64,
}

fn key_and_value(text: &str) -> Result<(String, Value), String> {
    let (key, value) = text.split_once('=').ok_or("write it as name=value")?;
    let value = serde_json::from_str(value).unwrap_or_else(|_| Value::from(value));
    Ok((key.to_owned(), value))
}

impl ScenarioArguments {
    fn changes(&self) -> Changes {
        let numbers = [
            ("days", self.days.map(Value::from)),
            ("seed", self.seed.map(Value::from)),
            ("concurrency", self.concurrency.map(Value::from)),
        ];
        let named = numbers
            .into_iter()
            .filter_map(|(name, value)| Some((name.to_owned(), value?)));
        Changes {
            options: self.options.iter().cloned().chain(named).collect(),
            settings: self.settings.clone(),
            players: self.players,
            cheaters_percent: self.cheaters,
        }
    }
}

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    match Cli::parse().command {
        Command::Run(arguments) => return run(&arguments).await,
        Command::Scenarios => {
            for (name, description) in built_in_scenarios()? {
                println!("{name:10} {description}");
            }
        }
        Command::Personas { name: None } => {
            for (name, persona) in persona_catalog()? {
                println!("{name:18} {}", Value::from(persona));
            }
        }
        Command::Personas { name: Some(name) } => {
            let persona = persona_catalog()?
                .remove(&name)
                .ok_or_else(|| format!("no persona called {name}"))?;
            println!("{}", serde_json::to_string_pretty(&persona)?);
        }
        Command::Show(arguments) => {
            let scenario = load(&arguments.scenario, &arguments.changes())?;
            println!("{}", serde_json::to_string_pretty(&scenario)?);
        }
        Command::PackStreets(arguments) => pack(&arguments)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn pack(arguments: &PackArguments) -> Result<(), Box<dyn Error>> {
    let center = LatLng::new(arguments.latitude, arguments.longitude)?;
    let roads = fs::read_to_string(&arguments.roads)?;
    let packed = pack_streets(&roads, &arguments.name, center, arguments.radius_km)?;
    fs::write(&arguments.output, serde_json::to_string(&packed)? + "\n")?;
    println!("Packed {} streets", packed.streets.len());
    Ok(())
}

async fn run(arguments: &RunArguments) -> Result<ExitCode, Box<dyn Error>> {
    let scenario = load(&arguments.scenario.scenario, &arguments.scenario.changes())?;
    let town = match &scenario.streets_file {
        Some(path) => Town::from_file(path)?,
        None => Town::zlin()?,
    };
    let options = Options {
        database_url: env::var(DATABASE_URL_VARIABLE)
            .map_err(|_| format!("{DATABASE_URL_VARIABLE} is not set"))?,
        keeps_database: arguments.keep_database,
        is_quiet: arguments.quiet,
    };
    let variants: Vec<VariantResult> = stream::iter(&scenario.variants)
        .map(|variant| play_variant(&scenario, variant, &town, &options))
        .buffered(arguments.parallel.max(1))
        .try_collect()
        .await?;
    let texts = Texts::load(&arguments.language)?;
    let page = write_report(&arguments.report, &scenario, &town, &variants, &texts)?;
    println!("{}", goal_lines(&variants, &texts));
    println!("{}", page.display());
    let are_goals_met = variants
        .iter()
        .flat_map(|variant| &variant.goals)
        .all(|goal| goal.is_met);
    Ok(if are_goals_met {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
