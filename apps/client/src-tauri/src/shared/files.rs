use std::{fs, io, path::Path};

const UNFINISHED_EXTENSION: &str = "partial";

pub fn read_if_exists(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn replace(path: &Path, text: &str) -> io::Result<()> {
    let unfinished = path.with_extension(UNFINISHED_EXTENSION);
    write_private(&unfinished, text)?;
    fs::rename(unfinished, path)
}

pub fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(unix)]
fn write_private(path: &Path, text: &str) -> io::Result<()> {
    use std::{io::Write, os::unix::fs::OpenOptionsExt};

    const ONLY_THE_OWNER: u32 = 0o600;
    fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(ONLY_THE_OWNER)
        .open(path)?
        .write_all(text.as_bytes())
}

#[cfg(not(unix))]
fn write_private(path: &Path, text: &str) -> io::Result<()> {
    fs::write(path, text)
}
