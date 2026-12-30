//! Links MuJoCo: the caller's own library, or the static one that this repository builds, checked by its SHA-256.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use sha2::{Digest, Sha256};

/// Written by the library workflow, for every target.
const SUMS: &str = include_str!("SHA256SUMS");

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=SHA256SUMS");
    println!("cargo::rerun-if-env-changed=MUJOCO_STATIC_DIR");
    println!("cargo::rerun-if-env-changed=MUJOCO_DYNAMIC_DIR");
    if env::var_os("DOCS_RS").is_some() {
        return;
    }
    if let Some(folder) = env::var_os("MUJOCO_DYNAMIC_DIR") {
        println!("cargo::rustc-link-search=native={}", folder.display());
        println!("cargo::rustc-link-lib=dylib=mujoco");
        return;
    }
    let folder = env::var_os("MUJOCO_STATIC_DIR").map_or_else(download, PathBuf::from);
    println!("cargo::rerun-if-changed={}", folder.display());
    println!("cargo::rustc-link-search=native={}", folder.display());
    println!("cargo::rustc-link-lib=static=mujoco");
    if env::var("CARGO_CFG_TARGET_VENDOR").as_deref() == Ok("apple") {
        println!("cargo::rustc-link-lib=dylib=c++");
    }
}

/// MuJoCo's version, and the build of our library of it.
fn version() -> (String, String) {
    let manifest = fs::read_to_string("Cargo.toml").expect("this crate's manifest");
    let (_, after) = manifest
        .split_once("[package.metadata.mujoco]")
        .expect("MuJoCo's version in the manifest");
    let mut quoted = after.split('"').skip(1).step_by(2).map(str::to_owned);
    let mut next = || quoted.next().expect("a version and a build");
    (next(), next())
}

fn download() -> PathBuf {
    let ((version, build), target) = (version(), env::var("TARGET").unwrap());
    let name = format!("mujoco-{version}-{target}");
    let file = format!("{name}.tar.gz");
    let sum = SUMS
        .lines()
        .find_map(|line| line.strip_suffix(&file)?.split_whitespace().next())
        .unwrap_or_else(|| {
            panic!(
                "there is no static MuJoCo for {target}: set MUJOCO_DYNAMIC_DIR to the folder with Google's library, \
                 or MUJOCO_STATIC_DIR to one with your own"
            )
        });
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let (archive, lib) = (out.join(&file), out.join(&name).join("lib"));
    if !archive.exists() || sha256(&archive) != sum {
        let url = format!(
            "https://github.com/timroboticus/mujoco-sys/releases/download/mujoco-{version}-{build}/{file}"
        );
        run(Command::new("curl")
            .args([
                "--fail",
                "--silent",
                "--show-error",
                "--location",
                "--retry",
                "3",
            ])
            .arg("--output")
            .args([archive.as_os_str(), url.as_ref()]));
        let found = sha256(&archive);
        assert_eq!(found, sum, "{url} is not the file that was published");
    }
    run(Command::new("tar").arg("xzf").arg(&file).current_dir(&out));
    lib
}

fn sha256(file: &Path) -> String {
    let sum = Sha256::digest(fs::read(file).expect("the downloaded library"));
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn run(command: &mut Command) {
    let done = command.status();
    assert!(done.is_ok_and(|s| s.success()), "failed: {command:?}");
}
