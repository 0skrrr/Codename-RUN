use super::owners::Owner;
use crate::shared::{api_error::ApiError, positions::hex_from_number};
use codename_run_api_contract::{
    ErrorCode, HEX_RESOLUTION, MAX_TERRITORY_BOX_DEGREES, OwnedHex, OwnerTerritory, PlayerId,
    TERRITORY_RESOLUTIONS, Territory, TerritoryQuery,
};
use sqlx::{FromRow, PgConnection, postgres::types::PgBox};
use std::collections::BTreeMap;

const HEXES_IN_BOX: &str = "
    SELECT hex, strength_percent AS amount, owner_id,
        players.number AS owner_number, players.name AS owner_name
    FROM hexes JOIN players ON players.id = hexes.owner_id
    WHERE center <@ $1
";
const NEIGHBORHOODS_IN_BOX: &str = "
    SELECT DISTINCT ON (area.hex) area.hex, area.amount, area.owner_id,
        players.number AS owner_number, players.name AS owner_name
    FROM (
        SELECT parent_9 AS hex, owner_id, count(*)::integer AS amount
        FROM hexes
        WHERE parent_9 IN (SELECT parent_9 FROM hexes WHERE center <@ $1)
        GROUP BY parent_9, owner_id
    ) area JOIN players ON players.id = area.owner_id
    ORDER BY area.hex, area.amount DESC, players.number
";
const REGIONS_IN_BOX: &str = "
    SELECT DISTINCT ON (area.hex) area.hex, area.amount, area.owner_id,
        players.number AS owner_number, players.name AS owner_name
    FROM (
        SELECT parent_7 AS hex, owner_id, count(*)::integer AS amount
        FROM hexes
        WHERE parent_7 IN (SELECT parent_7 FROM hexes WHERE center <@ $1)
        GROUP BY parent_7, owner_id
    ) area JOIN players ON players.id = area.owner_id
    ORDER BY area.hex, area.amount DESC, players.number
";

#[derive(FromRow)]
struct HexRow {
    hex: i64,
    amount: i32,
    #[sqlx(flatten)]
    owner: Owner,
}

pub fn box_of(west: f64, south: f64, east: f64, north: f64) -> Result<PgBox, ApiError> {
    let is_valid = (-180.0..=180.0).contains(&west)
        && (-180.0..=180.0).contains(&east)
        && (-90.0..=90.0).contains(&south)
        && (-90.0..=90.0).contains(&north)
        && west < east
        && south < north;
    if !is_valid {
        return Err(ApiError(ErrorCode::InvalidRequest));
    }
    Ok(PgBox {
        upper_right_x: east,
        upper_right_y: north,
        lower_left_x: west,
        lower_left_y: south,
    })
}

pub fn checked_box(query: &TerritoryQuery) -> Result<PgBox, ApiError> {
    let area = box_of(query.west, query.south, query.east, query.north)?;
    let (_, largest) = TERRITORY_RESOLUTIONS
        .into_iter()
        .zip(MAX_TERRITORY_BOX_DEGREES)
        .find(|(resolution, _)| *resolution == query.resolution)
        .ok_or(ApiError(ErrorCode::InvalidRequest))?;
    if query.east - query.west > largest || query.north - query.south > largest {
        return Err(ApiError(ErrorCode::AreaTooLarge));
    }
    Ok(area)
}

pub async fn read(
    connection: &mut PgConnection,
    viewer: PlayerId,
    area: PgBox,
    resolution: u8,
) -> Result<Territory, ApiError> {
    let statement = match resolution {
        HEX_RESOLUTION => HEXES_IN_BOX,
        9 => NEIGHBORHOODS_IN_BOX,
        _ => REGIONS_IN_BOX,
    };
    let rows: Vec<HexRow> = sqlx::query_as(statement)
        .bind(area)
        .fetch_all(connection)
        .await?;
    let mut by_owner: BTreeMap<i32, OwnerTerritory> = BTreeMap::new();
    for row in rows {
        let hex = OwnedHex(hex_from_number(row.hex)?.to_string(), row.amount);
        by_owner
            .entry(row.owner.owner_number)
            .or_insert_with(|| OwnerTerritory {
                owner: row.owner.seen_by(viewer),
                hexes: Vec::new(),
            })
            .hexes
            .push(hex);
    }
    Ok(Territory {
        resolution,
        owners: by_owner.into_values().collect(),
    })
}
