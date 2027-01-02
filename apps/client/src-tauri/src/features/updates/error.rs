use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateError {
    NotConfigured,
    Unreachable,
    #[cfg_attr(target_os = "android", expect(dead_code))]
    InstallFailed,
}
