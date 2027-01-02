use super::{files, problem::Problem};
use std::path::{Path, PathBuf};

const TOKEN_FILE: &str = "player-token";

pub struct Session {
    token_path: PathBuf,
}

impl Session {
    pub fn in_directory(directory: &Path) -> Self {
        Self {
            token_path: directory.join(TOKEN_FILE),
        }
    }

    pub fn token(&self) -> Result<Option<String>, Problem> {
        let token = files::read_if_exists(&self.token_path)?;
        Ok(token.filter(|token| !token.is_empty()))
    }

    pub fn save(&self, token: &str) -> Result<(), Problem> {
        Ok(files::replace(&self.token_path, token)?)
    }

    pub fn end(&self) -> Result<(), Problem> {
        Ok(files::remove_if_exists(&self.token_path)?)
    }
}
