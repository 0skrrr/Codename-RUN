use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
};

struct Site {
    folder: &'static str,
    constant: &'static str,
    build_command: &'static str,
}

const SITES: [Site; 2] = [
    Site {
        folder: "../admin/dist",
        constant: "PANEL_FILES",
        build_command: "pnpm --filter @codename-run/admin build",
    },
    Site {
        folder: "../client/dist",
        constant: "WEBSITE_FILES",
        build_command: "pnpm --filter @codename-run/client build",
    },
];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CI");
    println!("cargo:rerun-if-changed=db/migrations");
    SITES.iter().try_for_each(embed)
}

fn embed(site: &Site) -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={}", site.folder);
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join(site.folder);
    let mut files = Vec::new();
    if folder.is_dir() {
        collect_files(&folder, &mut files)?;
    } else if env::var_os("CI").is_some() && env::var("PROFILE")? == "release" {
        return Err(format!("{} is missing: run {}", site.folder, site.build_command).into());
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
    let Site { constant, .. } = site;
    let code = format!("static {constant}: &[(&str, &[u8])] = &[\n{entries}];\n");
    let name = format!("{}.rs", constant.to_lowercase());
    fs::write(Path::new(&env::var("OUT_DIR")?).join(name), code)?;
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
