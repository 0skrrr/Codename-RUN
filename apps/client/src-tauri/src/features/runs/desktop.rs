use super::device::RecorderDevice;
use tauri::AppHandle;

pub fn connect(_app: &AppHandle) -> Option<Box<dyn RecorderDevice>> {
    None
}
