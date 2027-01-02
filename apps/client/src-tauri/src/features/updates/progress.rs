use serde::Serialize;
use tauri::ipc::Channel;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DownloadProgress {
    percent: u8,
}

pub struct ProgressReporter {
    channel: Channel<DownloadProgress>,
    downloaded: u64,
    last: Option<DownloadProgress>,
}

impl ProgressReporter {
    pub fn new(channel: Channel<DownloadProgress>) -> Self {
        Self {
            channel,
            downloaded: 0,
            last: None,
        }
    }

    pub fn add(&mut self, bytes: usize, total: Option<u64>) {
        self.downloaded += bytes as u64;
        let Some(percent) = percent(self.downloaded, total) else {
            return;
        };
        let progress = DownloadProgress { percent };
        if self.last != Some(progress) && self.channel.send(progress).is_ok() {
            self.last = Some(progress);
        }
    }
}

fn percent(downloaded: u64, total: Option<u64>) -> Option<u8> {
    let total = total.filter(|total| *total > 0)?;
    u8::try_from(downloaded.min(total) * 100 / total).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tauri::ipc::InvokeResponseBody;

    #[test]
    fn reports_every_percent_once_and_never_more_than_a_hundred() {
        let sent = Arc::new(Mutex::new(Vec::new()));
        let received = Arc::clone(&sent);
        let mut reporter = ProgressReporter::new(Channel::new(move |body| {
            if let InvokeResponseBody::Json(json) = body {
                received.lock().unwrap().push(json);
            }
            Ok(())
        }));

        for bytes in [1, 1, 498, 600] {
            reporter.add(bytes, Some(1000));
        }

        assert_eq!(
            *sent.lock().unwrap(),
            [
                r#"{"percent":0}"#,
                r#"{"percent":50}"#,
                r#"{"percent":100}"#
            ]
        );
    }

    #[test]
    fn stays_silent_when_the_size_is_unknown() {
        assert_eq!(percent(10, None), None);
        assert_eq!(percent(10, Some(0)), None);
    }
}
