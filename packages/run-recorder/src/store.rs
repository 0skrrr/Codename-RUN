use crate::{
    journal::{JournalEntry, JournalReader},
    recording::{Recording, RecordingState},
};
use codename_run_api_contract::RunId;
use std::{
    fmt, fs, io,
    io::Write,
    path::{Path, PathBuf},
};

const JOURNAL_EXTENSION: &str = "jsonl";

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    NotFound,
    Unreadable,
    StillRecording,
}

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "the run files can't be used: {error}"),
            Self::NotFound => formatter.write_str("the run doesn't exist"),
            Self::Unreadable => formatter.write_str("the run file has no readable start"),
            Self::StillRecording => formatter.write_str("the run isn't finished"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            _ => Self::Io(error),
        }
    }
}

#[derive(Debug, Clone)]
pub struct StoredRun {
    pub id: RunId,
    pub recording: Recording,
}

#[derive(Debug, Clone)]
pub struct RunStore {
    directory: PathBuf,
}

impl RunStore {
    pub fn open(directory: &Path) -> Result<Self, StoreError> {
        fs::create_dir_all(directory)?;
        Ok(Self {
            directory: directory.to_owned(),
        })
    }

    pub fn journal_path(&self, id: RunId) -> PathBuf {
        self.directory
            .join(id.to_string())
            .with_extension(JOURNAL_EXTENSION)
    }

    pub fn load(&self, id: RunId) -> Result<Recording, StoreError> {
        let entries = JournalReader::new(&self.journal_path(id)).read_new_entries()?;
        Recording::from_entries(entries).ok_or(StoreError::Unreadable)
    }

    pub fn newest_first(&self) -> Result<Vec<StoredRun>, StoreError> {
        let mut runs: Vec<StoredRun> = self
            .run_ids()?
            .into_iter()
            .filter_map(|id| {
                let recording = self.load(id).ok()?;
                Some(StoredRun { id, recording })
            })
            .collect();
        runs.sort_by_key(|run| std::cmp::Reverse(run.recording.started_at_ms()));
        Ok(runs)
    }

    pub fn finish_interrupted(&self, id: RunId) -> Result<(), StoreError> {
        let recording = self.load(id)?;
        if recording.state() == RecordingState::Finished {
            return Ok(());
        }
        let entry = JournalEntry::Finished {
            at_ms: recording.last_saved_ms(),
        };
        let line = serde_json::to_string(&entry).map_err(io::Error::from)?;
        let mut journal = fs::OpenOptions::new()
            .append(true)
            .open(self.journal_path(id))?;
        journal.write_all(format!("\n{line}\n").as_bytes())?;
        journal.sync_all()?;
        Ok(())
    }

    pub fn delete_finished(&self, id: RunId) -> Result<(), StoreError> {
        if self.load(id)?.state() != RecordingState::Finished {
            return Err(StoreError::StillRecording);
        }
        Ok(fs::remove_file(self.journal_path(id))?)
    }

    pub fn run_ids(&self) -> Result<Vec<RunId>, StoreError> {
        let mut ids = Vec::new();
        for file in fs::read_dir(&self.directory)? {
            let path = file?.path();
            let is_journal = path
                .extension()
                .is_some_and(|extension| extension == JOURNAL_EXTENSION);
            let id = path
                .file_stem()
                .and_then(|stem| stem.to_str()?.parse().ok());
            if is_journal && let Some(id) = id {
                ids.push(id);
            }
        }
        Ok(ids)
    }
}
