use super::{
    motion::{Gait, Moment, Mover, move_along},
    phone::{Phone, record},
};
use crate::{
    features::scenarios::{Cheat, SatelliteReception},
    shared::{
        geo::{MS_PER_HOUR, moved},
        random::Dice,
    },
};
use codename_run_api_contract::{Activity, FinishedRun, RunKind};
use h3o::LatLng;

const CAR_KMH: [f64; 2] = [38.0, 60.0];
const SLOW_CAR_KMH: [f64; 2] = [19.0, 23.0];
const BUS_KMH: f64 = 42.0;
const BUS_RIDE: [f64; 2] = [0.4, 0.65];
const BIKE_KMH: [f64; 2] = [17.0, 23.0];
const ELECTRIC_BIKE_KMH: [f64; 2] = [38.0, 46.0];
const DRAWN_ROUTE_KMH: f64 = 11.0;
const REPLAY_SHAKE_METERS: f64 = 2.5;
const OTHER_TOWN_METERS: [f64; 2] = [-85_000.0, 10_000.0];
const CLOCK_CHANGE_MS: i64 = 5 * MS_PER_HOUR;

pub struct CheatSources<'a> {
    pub path: &'a [LatLng],
    pub kmh: f64,
    pub own_earlier: Option<&'a FinishedRun>,
    pub of_other: Option<&'a FinishedRun>,
}

pub fn cheated_recording(
    cheat: Cheat,
    sources: &CheatSources<'_>,
    phone: &Phone,
    dice: &mut Dice,
) -> Option<FinishedRun> {
    let on_foot = Mover::on_foot(sources.kmh);
    let travel = |mover: Mover, dice: &mut Dice| {
        let moments = move_along(sources.path, &mover, dice);
        record(
            &moments,
            Activity::Run,
            RunKind::Territory,
            phone,
            0.0,
            dice,
        )
    };
    let run = match cheat {
        Cheat::MockedLocation => faked(sources, phone, dice),
        Cheat::DrivesCar => travel(Mover::in_car(dice.between(CAR_KMH)), dice),
        Cheat::DrivesSlowly => travel(Mover::in_car(dice.between(SLOW_CAR_KMH)), dice),
        Cheat::TakesBus => {
            let moments = with_bus_ride(sources.path, &on_foot, dice);
            record(
                &moments,
                Activity::Run,
                RunKind::Territory,
                phone,
                0.0,
                dice,
            )
        }
        Cheat::RidesBikeAsRun => travel(Mover::on_bike(dice.between(BIKE_KMH)), dice),
        Cheat::RidesElectricBike => FinishedRun {
            activity: Some(Activity::Ride),
            ..travel(Mover::on_bike(dice.between(ELECTRIC_BIKE_KMH)), dice)
        },
        Cheat::RepeatsOwnRecording => sources.own_earlier?.clone(),
        Cheat::SharesRecording => sources.of_other?.clone(),
        Cheat::ReplaysOwnRecording => shaken(sources.own_earlier?, dice),
        Cheat::CopiesRival => shaken(sources.of_other?, dice),
        Cheat::DrawsRoute => drawn(sources.path, phone, dice),
        Cheat::JumpsToOtherTown => in_other_town(travel(on_foot, dice)),
        Cheat::ChangesClock => with_changed_clock(travel(on_foot, dice)),
        Cheat::UploadsOldRun | Cheat::UploadsFutureRun | Cheat::ImitatesRunner => {
            travel(on_foot, dice)
        }
    };
    Some(run)
}

fn faked(sources: &CheatSources<'_>, phone: &Phone, dice: &mut Dice) -> FinishedRun {
    let mover = Mover {
        gait: Gait::Machine,
        ..Mover::on_foot(sources.kmh)
    };
    let moments = move_along(sources.path, &mover, dice);
    let mocking = Phone {
        is_mocking: true,
        reception: Some(SatelliteReception::Good),
        ..phone.clone()
    };
    record(
        &moments,
        Activity::Run,
        RunKind::Territory,
        &mocking,
        0.0,
        dice,
    )
}

fn drawn(path: &[LatLng], phone: &Phone, dice: &mut Dice) -> FinishedRun {
    let moments = move_along(path, &Mover::machine(DRAWN_ROUTE_KMH), dice);
    let program = Phone {
        reception: None,
        has_step_sensor: false,
        ..phone.clone()
    };
    record(
        &moments,
        Activity::Run,
        RunKind::Territory,
        &program,
        0.0,
        dice,
    )
}

fn with_bus_ride(path: &[LatLng], on_foot: &Mover, dice: &mut Dice) -> Vec<Moment> {
    let at = |share: f64| (path.len() as f64 * share) as usize;
    let (on, off) = (at(BUS_RIDE[0]), at(BUS_RIDE[1]));
    let parts = [
        (&path[..=on.min(path.len() - 1)], *on_foot),
        (
            &path[on.min(off)..=off.min(path.len() - 1)],
            Mover::in_car(BUS_KMH),
        ),
        (&path[off.min(path.len())..], *on_foot),
    ];
    parts
        .into_iter()
        .flat_map(|(part, mover)| move_along(part, &mover, dice))
        .collect()
}

fn shaken(original: &FinishedRun, dice: &mut Dice) -> FinishedRun {
    change_positions(original.clone(), |position| {
        moved(
            position,
            REPLAY_SHAKE_METERS * dice.normal(),
            REPLAY_SHAKE_METERS * dice.normal(),
        )
    })
}

fn in_other_town(run: FinishedRun) -> FinishedRun {
    change_positions(run, |position| {
        moved(position, OTHER_TOWN_METERS[0], OTHER_TOWN_METERS[1])
    })
}

fn change_positions(mut run: FinishedRun, mut change: impl FnMut(LatLng) -> LatLng) -> FinishedRun {
    for point in run.segments.iter_mut().flat_map(|part| &mut part.points) {
        if let Ok(position) = LatLng::new(point.latitude, point.longitude) {
            let changed = change(position);
            (point.latitude, point.longitude) = (changed.lat(), changed.lng());
        }
    }
    run
}

fn with_changed_clock(mut run: FinishedRun) -> FinishedRun {
    for point in run.segments.iter_mut().flat_map(|part| &mut part.points) {
        point.gps_time_ms = point.gps_time_ms.map(|time| time + CLOCK_CHANGE_MS);
    }
    run
}
