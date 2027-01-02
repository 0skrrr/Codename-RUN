use crate::Platform;
use semver::Version;
use std::{fmt, str::FromStr};

pub const CLIENT_HEADER: &str = "x-codename-run-client";

const SEPARATOR: char = '/';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    pub platform: Platform,
    pub version: Version,
}

impl fmt::Display for Client {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}{SEPARATOR}{}",
            self.platform.name(),
            self.version
        )
    }
}

impl FromStr for Client {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .split_once(SEPARATOR)
            .and_then(|(platform, version)| {
                Some(Self {
                    platform: Platform::from_name(platform)?,
                    version: version.parse().ok()?,
                })
            })
            .ok_or("not a client like android/0.1.0")
    }
}
