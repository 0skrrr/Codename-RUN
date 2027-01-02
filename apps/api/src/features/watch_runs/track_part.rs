use codename_run_api_contract::{Activity, MAX_WATCH_PART_POINTS, TrackPoint};

const FORMAT_VERSION: u8 = 1;
const HEADER_BYTES: usize = 18;
const POINT_BYTES: usize = 10;
const MS_PER_SECOND: i64 = 1000;
const MICRODEGREES: f64 = 1_000_000.0;
const QUARTERS: f64 = 4.0;
const UNKNOWN_TIME: i32 = 0;
const UNKNOWN_ALTITUDE: i16 = i16::MIN;
const UNKNOWN_BYTE: u8 = u8::MAX;
const ONE_FOOT_CADENCE_LIMIT: u8 = 110;

pub struct TrackPart {
    pub segment_index: usize,
    gps_time_ms: Option<i64>,
    started_at_seconds: i32,
    latitude: i32,
    longitude: i32,
    points: Vec<u8>,
}

impl TrackPart {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let (header, points) = bytes.split_first_chunk::<HEADER_BYTES>()?;
        let &[version, segment_index, numbers @ ..] = header;
        let [started_at_seconds, latitude, longitude, gps_time_seconds] = four_numbers(&numbers);
        let point_count = points.len() / POINT_BYTES;
        let is_valid = version == FORMAT_VERSION
            && points.len() % POINT_BYTES == 0
            && (1..=MAX_WATCH_PART_POINTS).contains(&point_count);
        is_valid.then(|| Self {
            segment_index: usize::from(segment_index),
            gps_time_ms: (gps_time_seconds != UNKNOWN_TIME)
                .then(|| i64::from(gps_time_seconds) * MS_PER_SECOND),
            started_at_seconds,
            latitude,
            longitude,
            points: points.to_vec(),
        })
    }

    pub fn track_points(&self, activity: Activity) -> Vec<TrackPoint> {
        let mut seconds = i64::from(self.started_at_seconds);
        let mut latitude = i64::from(self.latitude);
        let mut longitude = i64::from(self.longitude);
        let mut gps_time_ms = self.gps_time_ms;
        let (points, _) = self.points.as_chunks::<POINT_BYTES>();
        points
            .iter()
            .map(|&[time, la, lb, oa, ob, aa, ab, speed, quality, cadence]| {
                seconds += i64::from(time);
                latitude += i64::from(i16::from_be_bytes([la, lb]));
                longitude += i64::from(i16::from_be_bytes([oa, ob]));
                TrackPoint {
                    recorded_at_ms: seconds * MS_PER_SECOND,
                    gps_time_ms: gps_time_ms.take(),
                    latitude: latitude as f64 / MICRODEGREES,
                    longitude: longitude as f64 / MICRODEGREES,
                    accuracy_meters: accuracy_meters(quality),
                    altitude_meters: altitude_meters(i16::from_be_bytes([aa, ab])),
                    altitude_accuracy_meters: None,
                    speed_meters_per_second: known(speed).map(|speed| f64::from(speed) / QUARTERS),
                    bearing_degrees: None,
                    steps_per_minute: steps_per_minute(cadence, activity),
                    is_mock: false,
                }
            })
            .collect()
    }
}

fn four_numbers(bytes: &[u8; HEADER_BYTES - 2]) -> [i32; 4] {
    let (numbers, _) = bytes.as_chunks::<4>();
    std::array::from_fn(|index| i32::from_be_bytes(numbers[index]))
}

fn known(value: u8) -> Option<u8> {
    Some(value).filter(|value| *value != UNKNOWN_BYTE)
}

fn altitude_meters(quarters: i16) -> Option<f64> {
    (quarters != UNKNOWN_ALTITUDE).then(|| f64::from(quarters) / QUARTERS)
}

fn accuracy_meters(quality: u8) -> Option<f64> {
    match quality {
        2 => Some(50.0),
        3 => Some(15.0),
        4 => Some(5.0),
        _ => None,
    }
}

fn steps_per_minute(cadence: u8, activity: Activity) -> Option<f64> {
    let cadence = known(cadence).filter(|_| activity == Activity::Run)?;
    let steps_counted = if cadence < ONE_FOOT_CADENCE_LIMIT {
        2.0
    } else {
        1.0
    };
    Some(f64::from(cadence) * steps_counted)
}
