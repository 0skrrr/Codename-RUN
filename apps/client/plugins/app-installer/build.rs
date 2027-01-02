const WEBVIEW_COMMANDS: &[&str] = &[];

fn main() {
    tauri_plugin::Builder::new(WEBVIEW_COMMANDS)
        .android_path("android")
        .build();
}
