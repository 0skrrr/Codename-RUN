use super::town::{COORDINATE_SCALE, PackedStreets, StreetClass};
use crate::shared::geo::METERS_PER_KM;
use h3o::LatLng;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

const TOLERANCE_METERS: f64 = 3.0;
const ATTRIBUTION: &str = "© OpenStreetMap contributors, ODbL 1.0";

type WholePoint = (i64, i64);

#[derive(Deserialize)]
struct Roads {
    features: Vec<Road>,
}

#[derive(Deserialize)]
struct Road {
    geometry: Geometry,
    properties: Properties,
}

#[derive(Deserialize)]
struct Geometry {
    #[serde(rename = "type")]
    kind: String,
    coordinates: Value,
}

#[derive(Deserialize)]
struct Properties {
    #[serde(default)]
    kind: String,
}

pub fn pack_streets(
    geojson: &str,
    name: &str,
    center: LatLng,
    radius_km: f64,
) -> Result<PackedStreets, serde_json::Error> {
    let roads: Roads = serde_json::from_str(geojson)?;
    let is_near = |point: &WholePoint| {
        position(*point).is_some_and(|at| at.distance_m(center) <= radius_km * METERS_PER_KM)
    };
    let mut lines = Vec::new();
    for road in roads.features {
        let Some(class) = class_of(&road.properties.kind) else {
            continue;
        };
        if road.geometry.kind != "LineString" {
            continue;
        }
        let points: Vec<[f64; 2]> = serde_json::from_value(road.geometry.coordinates)?;
        let whole: Vec<WholePoint> = points.into_iter().map(rounded).collect();
        lines.extend(
            whole
                .split(|point| !is_near(point))
                .filter(|part| part.len() > 1)
                .map(|part| (class, part.to_vec())),
        );
    }
    let uses = count_uses(&lines);
    Ok(PackedStreets {
        name: name.to_owned(),
        attribution: ATTRIBUTION.to_owned(),
        center: [center.lat(), center.lng()],
        streets: lines
            .into_iter()
            .map(|(class, line)| (class, to_steps(&simplified(&line, &uses))))
            .collect(),
    })
}

fn class_of(kind: &str) -> Option<StreetClass> {
    match kind {
        "secondary" | "secondary_link" | "tertiary" | "tertiary_link" | "primary"
        | "primary_link" => Some(StreetClass::Main),
        "residential" | "living_street" | "unclassified" | "pedestrian" | "service" => {
            Some(StreetClass::Street)
        }
        "footway" | "path" | "cycleway" | "track" | "steps" | "bridleway" => {
            Some(StreetClass::Path)
        }
        _ => None,
    }
}

fn rounded([longitude, latitude]: [f64; 2]) -> WholePoint {
    let whole = |degrees: f64| (degrees * COORDINATE_SCALE).round() as i64;
    (whole(longitude), whole(latitude))
}

fn position((x, y): WholePoint) -> Option<LatLng> {
    LatLng::new(y as f64 / COORDINATE_SCALE, x as f64 / COORDINATE_SCALE).ok()
}

fn count_uses(lines: &[(StreetClass, Vec<WholePoint>)]) -> HashMap<WholePoint, usize> {
    let mut uses = HashMap::new();
    for point in lines.iter().flat_map(|(_, line)| line) {
        *uses.entry(*point).or_insert(0) += 1;
    }
    uses
}

fn simplified(line: &[WholePoint], uses: &HashMap<WholePoint, usize>) -> Vec<WholePoint> {
    let mut kept: Vec<WholePoint> = Vec::new();
    for (index, point) in line.iter().enumerate() {
        let is_end = index == 0 || index + 1 == line.len();
        let is_crossing = uses.get(point).is_some_and(|count| *count > 1);
        let is_bend = !is_end && !is_crossing && {
            let before = kept.last().copied().unwrap_or(*point);
            distance_to_line(*point, before, line[index + 1]) > TOLERANCE_METERS
        };
        if is_end || is_crossing || is_bend {
            kept.push(*point);
        }
    }
    kept
}

fn distance_to_line(point: WholePoint, from: WholePoint, to: WholePoint) -> f64 {
    let sides = [(from, point), (point, to), (from, to)].map(|(one, other)| {
        position(one)
            .zip(position(other))
            .map_or(0.0, |(one, other)| one.distance_m(other))
    });
    let half = sides.iter().sum::<f64>() / 2.0;
    let area = sides
        .iter()
        .fold(half, |product, side| product * (half - side).max(0.0));
    2.0 * area.sqrt() / sides[2].max(1.0)
}

fn to_steps(line: &[WholePoint]) -> Vec<i64> {
    let mut previous = (0, 0);
    line.iter()
        .flat_map(|point| {
            let step = [point.0 - previous.0, point.1 - previous.1];
            previous = *point;
            step
        })
        .collect()
}
