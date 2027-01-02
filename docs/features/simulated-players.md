# Simulated players

Dozens or hundreds of artificial people play Codename RUN on the real server code, for days or weeks that pass in minutes. They show whether the rules are fun and fair, what the anti-cheat misses, and how fast the server is.

## It never touches real players
- The simulator starts the server **inside its own program**, on a random port of this computer, with a database it creates and deletes itself (`codename_run_simulation_…`).
- There is no option for a server address. It can't be pointed at the live server.
- The live server has no code for fake players, skipping time or lifting limits.
- `DATABASE_URL` must be a PostgreSQL server where it may create databases. The database named in the address is only used to connect.

## Start it on GitHub
Actions → **Simulated players** → Run workflow. Pick a scenario, change what you want, and download `simulation-report` at the end. Open `report.html` in a browser; it works offline. GitHub shows the button once the workflow is on `main`. The job turns red when a goal is missed.

## Start it on a computer
```sh
cargo build --profile simulation -p codename-run-simulator
target/simulation/codename-run-simulator run town
target/simulation/codename-run-simulator run cheaters --players 120 --cheaters 25 --days 14 --language cs
target/simulation/codename-run-simulator run takeover --setting rules.hexes.fadeDays=7 --report my-report
```

| Command | What it does |
|---|---|
| `run <scenario>` | Plays and writes `report.html` and `results.json` |
| `scenarios` | Lists the ready-made scenarios |
| `personas [name]` | Lists the kinds of players, or shows one |
| `show <scenario>` | Shows every option with its value, after your changes |
| `pack-streets` | Turns a GeoJSON file of roads into another town |

| Option | Meaning |
|---|---|
| `--players`, `--cheaters` | Scale the population, set the percent of cheaters |
| `--days`, `--seed` | How long, and which random players |
| `--setting KEY=VALUE` | Any live setting of the admin panel, for example `rules.hexes.maxStrength=5` |
| `--option PATH=VALUE` | Any option of the scenario, for example `network.lostAnswerPercent=20` |
| `--concurrency` | Requests at the same time |
| `--parallel` | Variants at the same time; use 1 when you measure speed |
| `--keep-database` | Leaves the database in place; delete it yourself later |

The exit code is 1 when a goal is missed.

## Scenarios
| Name | For |
|---|---|
| `smoke` | A quick check; also part of the tests |
| `town` | A believable month with 70 players |
| `cheaters` | Every way of cheating next to every kind of honest player |
| `honest` | Only honest players; nobody may be suspected |
| `takeover` | The same players under three strengths of land |
| `trade` | Bases, trade routes and shipments |
| `rush` | 200 players at once, for speed |

A scenario is a JSON file. Give `run` the path of your own; whatever it leaves out comes from `apps/simulator/scenarios/defaults.json`. Misspelled options are refused.

- `population`: groups of a persona with `count`, `joinsOnDay`, `leavesOnDay` and `changes`.
- `personas`: new kinds of players, `basedOn` an existing one.
- `errands` and `mischief`: how often players do each of 27 actions, and how often someone tries one of 15 attacks on the server.
- `network`: lost answers, double uploads and delays.
- `admins`: how many held runs they review, how often they are wrong, when they suspend.
- `variants`: the same players under different settings, side by side in the report.
- `goals`: limits that make the run pass or fail.

## What is real and what is not
- **Streets** of Zlín within 6 km, from OpenStreetMap. Runs follow them.
- **Recordings** have pace changes, corners, pauses, steps, and GPS errors for good, city and poor reception.
- **Requests** go over HTTP through the same API as the app.
- **Time**: after each simulated day, every time in the database and in the recordings that wait for a decision moves one day into the past. The server always sees the real clock, so nothing in it can be skipped.
- **Ground truth**: the simulator knows which runs are fake, so it can count missed cheats and wrongly suspected people.

After every day it compares the map, the players' numbers and the database. A difference, a server error, or an attack that succeeds is listed as a problem.

## Limits
- Simulated runs are only as believable as `recordings/`. Tune with real recordings before trusting small percentages.
- The yearly holiday limit uses the real calendar, so a simulation around New Year counts holidays in two years.
- The same seed gives the same players, routes and plans. Requests at the same time can arrive in a different order, so results differ slightly.
- Speed is measured on the computer that plays, together with the players, not on the live server.
- "Counted only as cycling" means a run without believable steps, which the server rewards like a ride. It counts as caught. The simulator works it out from the signals and `rules.antiCheat.doubtfulRunKmh`, because the server doesn't store it.
- `imitatesRunner` is a perfect fake. Nothing in a recording can prove it, so it is left out of the goal for caught cheats.
- A bus rider still runs part of the way. The fast part captures nothing, so a counted run there is a small loss.

## Extend it
- **A cheat:** add it to `Cheat` and `cheated_recording`, give it a persona and a `simulator.cheat.*` text.
- **An action of players:** add an `ErrandKind`, its weight in `defaults.json` and its function in `players/errands/`.
- **An attack:** the same with `MischiefKind` and `players/mischief.rs`. Report it as a problem when the server allows it.

The report is plain JavaScript in `apps/simulator/report/`, put into one file by the simulator. It has no build step, so the Rust build doesn't depend on Node.js. Data is embedded as JSON with `<` escaped, and the page may not load anything from the internet.
