use super::{error::UpdateError, http::get_json};
use codename_run_api_contract::{COMPATIBILITY_PATH, CompatibilityResponse};
use semver::Version;

const SERVER_URL: Option<&str> = option_env!("CODENAME_RUN_SERVER_URL");

#[cfg(target_os = "android")]
const PLATFORM: &str = "android";
#[cfg(target_os = "macos")]
const PLATFORM: &str = "macos";
#[cfg(target_os = "windows")]
const PLATFORM: &str = "windows";
#[cfg(target_os = "linux")]
const PLATFORM: &str = "linux";

pub fn check(version: Version) -> Result<CompatibilityResponse, UpdateError> {
    let server_url = SERVER_URL
        .filter(|url| !url.is_empty())
        .ok_or(UpdateError::NotConfigured)?;
    check_at(server_url, version)
}

fn check_at(server_url: &str, version: Version) -> Result<CompatibilityResponse, UpdateError> {
    let url = format!("{}{COMPATIBILITY_PATH}", server_url.trim_end_matches('/'));
    get_json(
        &url,
        &[("platform", PLATFORM), ("version", &version.to_string())],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use codename_run_api_contract::CompatibilityStatus;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn app_and_server_understand_each_other() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let server_url = format!("http://{}/codename-run", listener.local_addr().unwrap());
        let router = codename_run_api::build_router(
            &"/codename-run/".parse().unwrap(),
            codename_run_api::Database::not_set_up(),
        )
        .unwrap();
        tokio::spawn(async move { axum::serve(listener, router).await });

        let check = |version| {
            let server_url = server_url.clone();
            tokio::task::spawn_blocking(move || check_at(&server_url, version))
        };
        let current = check(Version::parse(env!("CARGO_PKG_VERSION")).unwrap());
        let outdated = check(Version::new(0, 0, 0));

        let current = current.await.unwrap().unwrap();
        let outdated = outdated.await.unwrap().unwrap();
        assert_eq!(current.status, CompatibilityStatus::Supported);
        assert_eq!(outdated.status, CompatibilityStatus::UpdateRequired);
    }
}
