use crate::shared::random::Dice;
use h3o::LatLng;

const KMH_PER_METER_PER_SECOND: f64 = 3.6;
const MAX_SECONDS: usize = 8 * 3600;
const SLOWEST_SHARE: f64 = 0.5;
const WALKING_KMH: f64 = 6.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gait {
    OnFoot,
    Pedalling,
    Sitting,
    Machine,
}

#[derive(Debug, Clone, Copy)]
pub struct Mover {
    pub kmh: f64,
    pub gait: Gait,
    pub unevenness: f64,
    pub settling_seconds: f64,
    pub acceleration: f64,
    pub stop_every_meters: f64,
    pub stop_seconds: [f64; 2],
}

#[derive(Debug, Clone, Copy)]
pub struct Moment {
    pub position: LatLng,
    pub meters_per_second: f64,
    pub steps_per_minute: f64,
}

impl Mover {
    pub fn on_foot(kmh: f64) -> Self {
        Self {
            kmh,
            gait: Gait::OnFoot,
            unevenness: 0.06,
            settling_seconds: 25.0,
            acceleration: 1.0,
            stop_every_meters: 1100.0,
            stop_seconds: [4.0, 25.0],
        }
    }

    pub fn on_bike(kmh: f64) -> Self {
        Self {
            kmh,
            gait: Gait::Pedalling,
            unevenness: 0.13,
            settling_seconds: 30.0,
            acceleration: 1.0,
            stop_every_meters: 2200.0,
            stop_seconds: [5.0, 40.0],
        }
    }

    pub fn in_car(kmh: f64) -> Self {
        Self {
            kmh,
            gait: Gait::Sitting,
            unevenness: 0.15,
            settling_seconds: 20.0,
            acceleration: 2.2,
            stop_every_meters: 600.0,
            stop_seconds: [5.0, 45.0],
        }
    }

    pub fn machine(kmh: f64) -> Self {
        Self {
            kmh,
            gait: Gait::Machine,
            unevenness: 0.0,
            settling_seconds: 1.0,
            acceleration: f64::INFINITY,
            stop_every_meters: f64::INFINITY,
            stop_seconds: [0.0, 0.0],
        }
    }
}

struct Walker<'a> {
    path: &'a [LatLng],
    leg: usize,
    along: f64,
}

impl Walker<'_> {
    fn advance(&mut self, mut meters: f64) -> Option<LatLng> {
        loop {
            let from = *self.path.get(self.leg)?;
            let to = *self.path.get(self.leg + 1)?;
            let length = from.distance_m(to);
            if self.along + meters < length {
                self.along += meters;
                let share = self.along / length;
                return LatLng::new(
                    from.lat() + (to.lat() - from.lat()) * share,
                    from.lng() + (to.lng() - from.lng()) * share,
                )
                .ok();
            }
            meters -= length - self.along;
            self.along = 0.0;
            self.leg += 1;
        }
    }
}

pub fn move_along(path: &[LatLng], mover: &Mover, dice: &mut Dice) -> Vec<Moment> {
    let mut walker = Walker {
        path,
        leg: 0,
        along: 0.0,
    };
    let cruising = mover.kmh / KMH_PER_METER_PER_SECOND;
    let memory = (-1.0 / mover.settling_seconds).exp();
    let (mut mood, mut speed, mut waiting, mut until_stop) =
        (0.0, 0.0_f64, 0.0, next_stop(mover, dice));
    let mut moments = Vec::new();
    while moments.len() < MAX_SECONDS {
        mood = mood * memory + mover.unevenness * (1.0 - memory * memory).sqrt() * dice.normal();
        let wanted = if waiting > 0.0 {
            0.0
        } else {
            cruising * (1.0 + mood).max(SLOWEST_SHARE)
        };
        speed += (wanted - speed).clamp(-2.0 * mover.acceleration, mover.acceleration);
        let Some(position) = walker.advance(speed) else {
            break;
        };
        moments.push(Moment {
            position,
            meters_per_second: speed,
            steps_per_minute: steps(mover.gait, speed, dice),
        });
        until_stop -= speed;
        if waiting > 0.0 {
            waiting -= 1.0;
        } else if until_stop <= 0.0 {
            waiting = dice.between(mover.stop_seconds);
            until_stop = next_stop(mover, dice);
        }
    }
    moments
}

fn next_stop(mover: &Mover, dice: &mut Dice) -> f64 {
    -mover.stop_every_meters * (1.0 - dice.share()).max(f64::MIN_POSITIVE).ln()
}

fn steps(gait: Gait, meters_per_second: f64, dice: &mut Dice) -> f64 {
    let kmh = meters_per_second * KMH_PER_METER_PER_SECOND;
    let steps = match gait {
        Gait::OnFoot if kmh < 1.0 => 0.0,
        Gait::OnFoot if kmh < WALKING_KMH => 112.0 + 4.0 * dice.normal(),
        Gait::OnFoot => 156.0 + 2.2 * (kmh - 8.0) + 3.0 * dice.normal(),
        Gait::Pedalling => (6.0 * dice.normal()).abs(),
        Gait::Sitting | Gait::Machine => 0.0,
    };
    steps.round().max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::geo::moved;

    #[test]
    fn a_runner_keeps_roughly_the_chosen_speed() {
        let start = LatLng::new(49.2264, 17.6671).unwrap();
        let path = [start, moved(start, 5000.0, 0.0)];
        let moments = move_along(&path, &Mover::on_foot(10.0), &mut Dice::new(1, "pace"));
        let kmh = 5.0 / (moments.len() as f64 / 3600.0);

        assert!((8.8..=10.3).contains(&kmh), "{kmh}");
    }
}
