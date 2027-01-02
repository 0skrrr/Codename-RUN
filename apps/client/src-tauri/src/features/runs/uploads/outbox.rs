use super::{super::error::RunError, UploadSummary};
use codename_run_api_contract::{FinishedRun, RunId};
use codename_run_recorder::{RecordingState, RunStore, StoreError};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

const MARKS_DIRECTORY: &str = "uploads";
const TOKEN_FILE: &str = "player-token";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadMark {
    Uploaded,
    Refused,
    DeletionWaiting,
}

pub struct Outbox {
    store: RunStore,
    marks_directory: PathBuf,
    token_path: PathBuf,
    marks_lock: Mutex<()>,
}

impl UploadMark {
    const ALL: [Self; 3] = [Self::Uploaded, Self::Refused, Self::DeletionWaiting];

    fn extension(self) -> &'static str {
        match self {
            Self::Uploaded => "uploaded",
            Self::Refused => "refused",
            Self::DeletionWaiting => "delete",
        }
    }
}

impl Outbox {
    pub fn open(runs_directory: &Path) -> Result<Self, RunError> {
        let store = RunStore::open(runs_directory)?;
        let marks_directory = runs_directory.join(MARKS_DIRECTORY);
        fs::create_dir_all(&marks_directory).map_err(StoreError::from)?;
        Ok(Self {
            store,
            token_path: marks_directory.join(TOKEN_FILE),
            marks_directory,
            marks_lock: Mutex::new(()),
        })
    }

    pub fn delete_run(&self, id: RunId) -> Result<(), RunError> {
        let _guard = self.lock_marks();
        if self.token()?.is_some() {
            self.write_mark(id, UploadMark::DeletionWaiting)?;
        }
        if let Err(error) = self.store.delete_finished(id) {
            self.remove_mark(id, UploadMark::DeletionWaiting)?;
            return Err(error.into());
        }
        self.remove_mark(id, UploadMark::Uploaded)?;
        self.remove_mark(id, UploadMark::Refused)
    }

    pub fn has_work(&self) -> Result<bool, RunError> {
        Ok(!self.waiting()?.is_empty() || !self.deletions()?.is_empty())
    }

    pub fn waiting(&self) -> Result<Vec<RunId>, RunError> {
        let mut ids = self.store.run_ids()?;
        ids.retain(|id| {
            !UploadMark::ALL
                .iter()
                .any(|mark| self.mark_path(*id, *mark).exists())
                && self.is_finished(*id)
        });
        Ok(ids)
    }

    pub fn deletions(&self) -> Result<Vec<RunId>, RunError> {
        self.marked(UploadMark::DeletionWaiting)
    }

    pub fn finished_run(&self, id: RunId) -> Result<Option<FinishedRun>, RunError> {
        match self.store.load(id) {
            Ok(recording) => Ok(recording.into_finished_run()),
            Err(StoreError::NotFound | StoreError::Unreadable) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub fn mark_sent(&self, id: RunId, mark: UploadMark) -> Result<(), RunError> {
        let _guard = self.lock_marks();
        if self.store.journal_path(id).exists() {
            self.write_mark(id, mark)?;
        }
        Ok(())
    }

    pub fn forget(&self, id: RunId) -> Result<(), RunError> {
        self.remove_mark(id, UploadMark::DeletionWaiting)
    }

    pub fn summary(&self) -> Result<UploadSummary, RunError> {
        Ok(UploadSummary {
            waiting: self.waiting()?.len(),
            refused: self.marked(UploadMark::Refused)?.len(),
        })
    }

    pub fn token(&self) -> Result<Option<String>, RunError> {
        match fs::read_to_string(&self.token_path) {
            Ok(token) => Ok(Some(token).filter(|token| !token.is_empty())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(StoreError::from(error).into()),
        }
    }

    pub fn save_token(&self, token: &str) -> Result<(), RunError> {
        let unfinished = self.token_path.with_extension("partial");
        fs::write(&unfinished, token)
            .and_then(|()| fs::rename(&unfinished, &self.token_path))
            .map_err(|error| StoreError::from(error).into())
    }

    fn is_finished(&self, id: RunId) -> bool {
        self.store
            .load(id)
            .is_ok_and(|recording| recording.state() == RecordingState::Finished)
    }

    fn marked(&self, mark: UploadMark) -> Result<Vec<RunId>, RunError> {
        let mut ids = Vec::new();
        for file in fs::read_dir(&self.marks_directory).map_err(StoreError::from)? {
            let path = file.map_err(StoreError::from)?.path();
            let has_mark = path.extension().is_some_and(|it| it == mark.extension());
            let id = path
                .file_stem()
                .and_then(|stem| stem.to_str()?.parse().ok());
            if has_mark && let Some(id) = id {
                ids.push(id);
            }
        }
        Ok(ids)
    }

    fn write_mark(&self, id: RunId, mark: UploadMark) -> Result<(), RunError> {
        fs::write(self.mark_path(id, mark), "").map_err(|error| StoreError::from(error).into())
    }

    fn remove_mark(&self, id: RunId, mark: UploadMark) -> Result<(), RunError> {
        match fs::remove_file(self.mark_path(id, mark)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(StoreError::from(error).into())
            }
            _ => Ok(()),
        }
    }

    fn mark_path(&self, id: RunId, mark: UploadMark) -> PathBuf {
        self.marks_directory
            .join(id.to_string())
            .with_extension(mark.extension())
    }

    fn lock_marks(&self) -> MutexGuard<'_, ()> {
        self.marks_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
