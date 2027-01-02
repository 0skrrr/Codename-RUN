use super::{error::UpdateError, http::agent, progress::ProgressReporter};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(30);
const CHUNK_BYTES: usize = 64 * 1024;
const UNFINISHED_EXTENSION: &str = "part";

pub fn download_once(
    url: &str,
    directory: &Path,
    file_name: &str,
    progress: &mut ProgressReporter,
) -> Result<PathBuf, UpdateError> {
    let finished = directory.join(file_name);
    remove_other_files(directory, &finished)?;
    if finished.exists() {
        return Ok(finished);
    }
    let unfinished = finished.with_added_extension(UNFINISHED_EXTENSION);
    download(url, &unfinished, progress)?;
    fs::rename(&unfinished, &finished).map_err(|_| UpdateError::InstallFailed)?;
    Ok(finished)
}

fn download(url: &str, file: &Path, progress: &mut ProgressReporter) -> Result<(), UpdateError> {
    let response = agent(DOWNLOAD_TIMEOUT)
        .get(url)
        .call()
        .map_err(|_| UpdateError::Unreachable)?;
    let mut body = response.into_body();
    let total = body.content_length();
    let mut reader = body.as_reader();
    let mut output = File::create(file).map_err(|_| UpdateError::InstallFailed)?;
    let mut chunk = vec![0; CHUNK_BYTES];
    let mut downloaded = 0;
    loop {
        let length = reader
            .read(&mut chunk)
            .map_err(|_| UpdateError::Unreachable)?;
        if length == 0 {
            break;
        }
        output
            .write_all(&chunk[..length])
            .map_err(|_| UpdateError::InstallFailed)?;
        downloaded += length as u64;
        progress.add(length, total);
    }
    match total {
        Some(total) if total != downloaded => Err(UpdateError::Unreachable),
        _ => output.sync_all().map_err(|_| UpdateError::InstallFailed),
    }
}

fn remove_other_files(directory: &Path, keep: &Path) -> Result<(), UpdateError> {
    let entries = fs::read_dir(directory).map_err(|_| UpdateError::InstallFailed)?;
    for path in entries.flatten().map(|entry| entry.path()) {
        if path != keep {
            fs::remove_file(path).map_err(|_| UpdateError::InstallFailed)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};
    use tauri::ipc::Channel;

    fn serve_once(response: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/app.apk", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            assert_ne!(stream.read(&mut [0; 1024]).unwrap(), 0);
            stream.write_all(response.as_bytes()).unwrap();
        });
        url
    }

    fn silent() -> ProgressReporter {
        ProgressReporter::new(Channel::new(|_| Ok(())))
    }

    #[test]
    fn keeps_a_finished_download_and_removes_older_ones() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("old.apk"), "old").unwrap();
        let url = serve_once("HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nnew");

        let first = download_once(&url, directory.path(), "new.apk", &mut silent()).unwrap();
        let second = download_once(&url, directory.path(), "new.apk", &mut silent()).unwrap();

        assert_eq!(first, second);
        assert_eq!(fs::read_to_string(first).unwrap(), "new");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn never_keeps_half_a_download() {
        let directory = tempfile::tempdir().unwrap();
        let url = serve_once("HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nhalf");

        let result = download_once(&url, directory.path(), "new.apk", &mut silent());

        assert_eq!(result, Err(UpdateError::Unreachable));
        assert!(!directory.path().join("new.apk").exists());
    }
}
