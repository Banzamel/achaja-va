//! `cargo xtask <task>` (run from src-tauri, or through `npm run …`, which starts it in the
//! tauri-build Docker image): Achaja's build and release helpers, in Rust instead of Node scripts.
//!   version stamp | check [tag] | notes [file]   - CHANGELOG.md and package.json's version
//!   manifests [bundle dir]                         - release/AchajaSetup-<v>.exe and latest.json
//!   manifests-mac [bundle dir]                     - release/Achaja-<v>.dmg, .app.tar.gz, mac.json
//!   fetch-vosk                                     - libvosk and its DLLs into resources/vosk

mod manifests;
mod version;
mod vosk;

use std::path::PathBuf;
use std::process::ExitCode;

/// The repository root (xtask lives in src-tauri/xtask).
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// package.json's version: the single source of truth.
pub fn package_version() -> Result<String, String> {
    let text = std::fs::read_to_string(root().join("package.json")).map_err(|e| format!("package.json: {e}"))?;
    let package: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("package.json: {e}"))?;
    package["version"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "package.json has no version".to_string())
}

fn run(args: &[String]) -> Result<(), String> {
    let arg = |i: usize| args.get(i).map(String::as_str);
    match (arg(0), arg(1)) {
        (Some("version"), Some("stamp")) => version::stamp(),
        (Some("version"), Some("check")) => version::check(arg(2)),
        (Some("version"), Some("notes")) => version::notes(arg(2).unwrap_or("release-notes.md")),
        (Some("manifests"), dir) => manifests::write(dir),
        (Some("manifests-mac"), dir) => manifests::write_mac(dir),
        (Some("fetch-vosk"), _) => vosk::fetch(),
        _ => Err(
            "usage: cargo xtask version stamp|check [tag]|notes [file] | manifests[-mac] [bundle dir] | fetch-vosk"
                .into(),
        ),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("✖ {error}");
            ExitCode::FAILURE
        }
    }
}
