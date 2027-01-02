use super::{
    files,
    problem::Problem,
    server::{Answer, GameServer},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fs,
    path::{Path, PathBuf},
};

const DIRECTORY: &str = "last-known";

pub struct LastKnown {
    directory: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fetched<T> {
    pub value: T,
    pub is_live: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedAnswer {
    path: String,
    etag: Option<String>,
    text: String,
}

impl LastKnown {
    pub fn open(parent: &Path) -> Result<Self, Problem> {
        let directory = parent.join(DIRECTORY);
        fs::create_dir_all(&directory)?;
        Ok(Self { directory })
    }

    pub fn fetch<T: DeserializeOwned>(
        &self,
        server: &GameServer,
        name: &str,
        path: &str,
    ) -> Result<Fetched<T>, Problem> {
        self.fetch_if(server, name, path, |_| true)
    }

    pub fn fetch_if<T: DeserializeOwned>(
        &self,
        server: &GameServer,
        name: &str,
        path: &str,
        is_usable: impl Fn(&T) -> bool,
    ) -> Result<Fetched<T>, Problem> {
        let saved = self.read(name)?;
        let etag = saved
            .as_ref()
            .filter(|saved| saved.path == path)
            .and_then(|saved| saved.etag.as_deref());
        match (server.get_if_changed(path, etag), saved) {
            (Ok(Answer::NotModified), Some(saved)) => Ok(live(parse(&saved.text)?)),
            (Ok(Answer::NotModified), None) => Err(Problem::Unexpected),
            (Ok(Answer::Body { text, etag }), _) => {
                let value = parse(&text)?;
                if !is_usable(&value) {
                    return Err(Problem::Unexpected);
                }
                self.save(
                    name,
                    &SavedAnswer {
                        path: path.to_owned(),
                        etag,
                        text,
                    },
                )?;
                Ok(live(value))
            }
            (Err(problem), Some(saved)) if problem.is_temporary() => Ok(Fetched {
                value: parse(&saved.text)?,
                is_live: false,
            }),
            (Err(problem), _) => Err(problem),
        }
    }

    pub fn saved<T: DeserializeOwned>(&self, name: &str) -> Result<Option<T>, Problem> {
        Ok(self.read(name)?.and_then(|saved| parse(&saved.text).ok()))
    }

    pub fn forget(&self, names: &[&str]) -> Result<(), Problem> {
        for name in names {
            files::remove_if_exists(&self.file(name))?;
        }
        Ok(())
    }

    fn read(&self, name: &str) -> Result<Option<SavedAnswer>, Problem> {
        let text = files::read_if_exists(&self.file(name))?;
        Ok(text.and_then(|text| parse(&text).ok()))
    }

    fn save(&self, name: &str, answer: &SavedAnswer) -> Result<(), Problem> {
        let text = serde_json::to_string(answer).map_err(Problem::unexpected)?;
        Ok(files::replace(&self.file(name), &text)?)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.directory.join(name).with_extension("json")
    }
}

fn live<T>(value: T) -> Fetched<T> {
    Fetched {
        value,
        is_live: true,
    }
}

fn parse<T: DeserializeOwned>(text: &str) -> Result<T, Problem> {
    serde_json::from_str(text).map_err(Problem::unexpected)
}
