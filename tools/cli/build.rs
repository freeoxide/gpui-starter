use std::path::{Path, PathBuf};
use std::{env, fs, io};

const DIRS: &[&str] = &[
    "src",
    "assets",
    "locales",
    "themes",
    "crates/gpui-auth",
    "demo/collab-protocol",
    "demo/collab-server",
];
const FILES: &[&str] = &[
    "modules.toml",
    "Cargo.toml",
    "Cargo.lock",
    "LICENSE",
    "build.rs",
];

// why: Cargo leaves nested packages out of a published crate, so manifests ship under another name.
const PACKED_MANIFEST: &str = "Cargo.toml.packed";

fn copy_file(from: &Path, to_dir: &Path) -> io::Result<()> {
    let name = from.file_name().unwrap_or_default();
    let name = if name == PACKED_MANIFEST {
        "Cargo.toml".as_ref()
    } else {
        name
    };
    fs::write(to_dir.join(name), fs::read(from)?)
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to.join(entry.file_name()))?;
        } else {
            copy_file(&entry.path(), to)?;
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let packed = crate_dir.join("template");
    let root = if packed.is_dir() {
        packed
    } else {
        crate_dir.join("../..")
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default()).join("template");
    if out.exists() {
        fs::remove_dir_all(&out)?;
    }
    fs::create_dir_all(&out)?;

    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(desktop_window)");
    let native = match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos" | "windows" | "linux") => env::var_os("CARGO_FEATURE_APP"),
        _ => None,
    };
    if native.is_some() {
        println!("cargo::rustc-cfg=desktop_window");
    }
    for dir in DIRS {
        let from = root.join(dir);
        println!("cargo::rerun-if-changed={}", from.display());
        copy_dir(&from, &out.join(dir))?;
    }
    for file in FILES {
        let plain = root.join(file);
        let from = if plain.is_file() {
            plain
        } else {
            root.join(format!("{file}.packed"))
        };
        println!("cargo::rerun-if-changed={}", from.display());
        copy_file(&from, &out)?;
    }
    Ok(())
}
