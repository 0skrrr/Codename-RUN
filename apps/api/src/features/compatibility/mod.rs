mod client_check;

pub use client_check::for_supported_clients;

use axum::{
    Json,
    extract::{Query, State},
};
use codename_run_api_contract::{
    CompatibilityQuery, CompatibilityResponse, CompatibilityStatus, Platform,
};
use semver::Version;
use serde::Deserialize;
use std::sync::Arc;

const MINIMUM_VERSIONS_JSON: &str = include_str!("../../../minimum-client-versions.json");
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MinimumVersionsFile {
    android: Version,
    macos: Version,
    windows: Version,
    linux: Version,
    garmin: Version,
}

#[derive(Debug)]
pub struct MinimumVersions {
    by_platform: MinimumVersionsFile,
    server: Version,
}

impl MinimumVersions {
    pub fn load() -> Result<Self, serde_json::Error> {
        Ok(Self {
            by_platform: serde_json::from_str(MINIMUM_VERSIONS_JSON)?,
            server: serde_json::from_value(SERVER_VERSION.into())?,
        })
    }

    fn for_platform(&self, platform: Platform) -> &Version {
        match platform {
            Platform::Android => &self.by_platform.android,
            Platform::Macos => &self.by_platform.macos,
            Platform::Windows => &self.by_platform.windows,
            Platform::Linux => &self.by_platform.linux,
            Platform::Garmin => &self.by_platform.garmin,
        }
    }

    fn check(&self, client: &CompatibilityQuery) -> CompatibilityResponse {
        let minimum_version = self.for_platform(client.platform).clone();
        let status = if client.version < minimum_version {
            CompatibilityStatus::UpdateRequired
        } else {
            CompatibilityStatus::Supported
        };
        CompatibilityResponse {
            status,
            minimum_version,
            server_version: self.server.clone(),
        }
    }
}

pub async fn check_compatibility(
    State(minimum_versions): State<Arc<MinimumVersions>>,
    Query(client): Query<CompatibilityQuery>,
) -> Json<CompatibilityResponse> {
    Json(minimum_versions.check(&client))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_requires_a_version_newer_than_this_release() {
        let versions = MinimumVersions::load().unwrap();

        for platform in Platform::ALL {
            assert!(versions.for_platform(platform) <= &versions.server);
        }
    }

    #[test]
    fn asks_only_versions_below_the_minimum_to_update() {
        let versions = MinimumVersions {
            by_platform: MinimumVersionsFile {
                android: Version::new(0, 3, 0),
                macos: Version::new(0, 1, 0),
                windows: Version::new(0, 1, 0),
                linux: Version::new(0, 1, 0),
                garmin: Version::new(0, 1, 0),
            },
            server: Version::new(0, 4, 0),
        };
        let status = |platform, minor| {
            let version = Version::new(0, minor, 0);
            versions
                .check(&CompatibilityQuery { platform, version })
                .status
        };

        assert_eq!(
            status(Platform::Android, 2),
            CompatibilityStatus::UpdateRequired
        );
        assert_eq!(status(Platform::Android, 3), CompatibilityStatus::Supported);
        assert_eq!(status(Platform::Macos, 2), CompatibilityStatus::Supported);
    }
}
