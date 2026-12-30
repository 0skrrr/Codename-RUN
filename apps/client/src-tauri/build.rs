fn main() {
    println!("cargo:rerun-if-env-changed=CODENAME_RUN_SERVER_URL");
    tauri_build::build();
}
