use codename_run_api_contract::{MapArea, MapBounds, MapPosition};
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

const VERSION_BYTES: usize = 8;

pub struct StoredArea {
    pub summary: MapArea,
    pub packed: &'static [u8],
}

pub static AREAS: LazyLock<Vec<StoredArea>> = LazyLock::new(|| vec![zlin()]);

fn zlin() -> StoredArea {
    let packed = include_bytes!("../../../map-areas/zlin.json.gz");
    StoredArea {
        summary: MapArea {
            id: "zlin".into(),
            name: "Zlín".into(),
            version: version_of(packed),
            bounds: MapBounds {
                west: 17.347,
                south: 48.964,
                east: 18.249,
                north: 49.396,
            },
            center: MapPosition {
                longitude: 17.6667,
                latitude: 49.2265,
            },
        },
        packed,
    }
}

fn version_of(packed: &[u8]) -> String {
    Sha256::digest(packed)
        .iter()
        .take(VERSION_BYTES)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
