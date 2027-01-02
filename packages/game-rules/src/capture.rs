pub const FULL_STEP_PERCENT: i32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holding {
    Unowned { progress_percent: i32 },
    Mine { strength_percent: i32 },
    Rival { strength_percent: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capture {
    Started { progress_percent: i32 },
    Claimed { strength_percent: i32 },
    Strengthened { strength_percent: i32 },
    Kept { strength_percent: i32 },
    Weakened { strength_percent: i32 },
    Taken { strength_percent: i32 },
}

impl Holding {
    pub fn pass(self, power_percent: i32, max_steps: i32) -> Capture {
        match self {
            Self::Unowned { progress_percent } => claim(progress_percent + power_percent),
            Self::Mine { strength_percent } => strengthen(
                strength_percent,
                power_percent,
                max_steps * FULL_STEP_PERCENT,
            ),
            Self::Rival { strength_percent } => wear_down(strength_percent - power_percent),
        }
    }
}

fn claim(progress_percent: i32) -> Capture {
    if progress_percent < FULL_STEP_PERCENT {
        Capture::Started { progress_percent }
    } else {
        Capture::Claimed {
            strength_percent: FULL_STEP_PERCENT,
        }
    }
}

fn strengthen(before: i32, power_percent: i32, max_percent: i32) -> Capture {
    let strength_percent = (before + power_percent).min(max_percent);
    if strength_percent > before {
        Capture::Strengthened { strength_percent }
    } else {
        Capture::Kept { strength_percent }
    }
}

fn wear_down(strength_percent: i32) -> Capture {
    if strength_percent > 0 {
        Capture::Weakened { strength_percent }
    } else {
        Capture::Taken {
            strength_percent: FULL_STEP_PERCENT,
        }
    }
}
