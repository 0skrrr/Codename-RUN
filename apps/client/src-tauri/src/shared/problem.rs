use codename_run_api_contract::ErrorCode;
use serde::{Serialize, Serializer};
use std::{fmt::Display, io};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    NotConfigured,
    Unreachable,
    StorageFailed,
    Unexpected,
    Refused(ErrorCode),
}

impl Problem {
    pub fn unreachable(cause: impl Display) -> Self {
        eprintln!("The server can't be reached: {cause}");
        Self::Unreachable
    }

    pub fn unexpected(cause: impl Display) -> Self {
        eprintln!("Unexpected answer or request: {cause}");
        Self::Unexpected
    }

    pub fn is_temporary(self) -> bool {
        matches!(
            self,
            Self::Unreachable
                | Self::Unexpected
                | Self::Refused(ErrorCode::Unavailable | ErrorCode::Unknown)
        )
    }
}

impl From<io::Error> for Problem {
    fn from(error: io::Error) -> Self {
        eprintln!("The app's files can't be used: {error}");
        Self::StorageFailed
    }
}

impl Serialize for Problem {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NotConfigured => serializer.serialize_str("notConfigured"),
            Self::Unreachable => serializer.serialize_str("unreachable"),
            Self::StorageFailed => serializer.serialize_str("storageFailed"),
            Self::Unexpected => serializer.serialize_str("unexpected"),
            Self::Refused(code) => code.serialize(serializer),
        }
    }
}
