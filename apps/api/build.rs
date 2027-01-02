use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
};

const PANEL_FOLDER: &str = "../admin/dist";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CI");
    println!("cargo:rerun-if-changed=db/migrations");
    println!("cargo:rerun-if-changed={PANEL_FOLDER}");
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join(PANEL_FOLDER);
    let mut files = Vec::new();
    if folder.is_dir() {
        collect_files(&folder, &mut files)?;
    } else if env::var_os("CI").is_some() && env::var("PROFILE")? == "release" {
        return Err(
            "the admin panel is missing: run pnpm --filter @codename-run/admin build".into(),
        );
    }
    files.sort();
    let mut entries = String::new();
    for file in files {
        let name = file
            .strip_prefix(&folder)?
            .to_string_lossy()
            .replace('\\', "/");
        entries.push_str(&format!(
            "({name:?}, include_bytes!({file:?}).as_slice()),\n"
        ));
    }
    let code = format!("static PANEL_FILES: &[(&str, &[u8])] = &[\n{entries}];\n");
    fs::write(
        Path::new(&env::var("OUT_DIR")?).join("panel_files.rs"),
        code,
    )?;
    Ok(())
}

fn collect_files(folder: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}
