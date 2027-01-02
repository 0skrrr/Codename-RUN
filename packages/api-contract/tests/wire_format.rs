use codename_run_api_contract::{
    CompatibilityQuery, CompatibilityResponse, CompatibilityStatus, Platform,
};
use semver::Version;
use serde_json::json;

#[test]
fn response_keeps_its_published_json_shape() {
    let response = CompatibilityResponse {
        status: CompatibilityStatus::UpdateRequired,
        minimum_version: Version::new(0, 2, 0),
        server_version: Version::new(0, 3, 1),
    };

    assert_eq!(
        serde_json::to_value(response).unwrap(),
        json!({ "status": "updateRequired", "minimumVersion": "0.2.0", "serverVersion": "0.3.1" })
    );
}

#[test]
fn older_apps_can_read_responses_with_new_fields() {
    let response: CompatibilityResponse = serde_json::from_value(json!({
        "status": "supported",
        "minimumVersion": "0.1.0",
        "serverVersion": "0.9.0",
        "addedLater": true
    }))
    .unwrap();

    assert_eq!(response.status, CompatibilityStatus::Supported);
}

#[test]
fn query_rejects_unknown_fields() {
    let query = json!({ "platform": "android", "version": "0.1.0", "admin": true });

    assert!(serde_json::from_value::<CompatibilityQuery>(query).is_err());
}

#[test]
fn platforms_use_the_names_the_release_files_use() {
    let names = [
        Platform::Android,
        Platform::Macos,
        Platform::Windows,
        Platform::Linux,
    ]
    .map(|platform| serde_json::to_value(platform).unwrap());

    assert_eq!(names, ["android", "macos", "windows", "linux"]);
}
