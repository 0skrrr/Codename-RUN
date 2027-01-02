use codename_run_api_contract::{Activity, Platform, RunKind, TrackPoint};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

const LINE_END: u8 = b'\n';

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartedEntry {
    pub at_ms: i64,
    pub format_version: u32,
    pub platform: Platform,
    pub app_version: Version,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<Activity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<RunKind>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum JournalEntry {
    Started(StartedEntry),
    Point(TrackPoint),
    Paused { at_ms: i64 },
    Resumed { at_ms: i64 },
    Finished { at_ms: i64 },
}

#[derive(Debug)]
pub struct JournalReader {
    path: PathBuf,
    read_bytes: u64,
}

impl JournalReader {
    pub fn new(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            read_bytes: 0,
        }
    }

    pub fn read_new_entries(&mut self) -> io::Result<Vec<JournalEntry>> {
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(self.read_bytes))?;
        let mut unread = Vec::new();
        file.read_to_end(&mut unread)?;

        let complete_length = unread
            .iter()
            .rposition(|byte| *byte == LINE_END)
            .map_or(0, |index| index + 1);
        self.read_bytes += complete_length as u64;
        Ok(unread[..complete_length]
            .split(|byte| *byte == LINE_END)
            .filter_map(|line| serde_json::from_slice(line).ok())
            .collect())
    }
}
