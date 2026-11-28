//! The release files: the signed NSIS setup copied into release/ under its release name
//! (AchajaSetup-<version>.exe - the name the Python versions' updater looks for, so they update
//! straight into this installer) and latest.json for the Tauri updater, with the setup's minisign
//! signature inside it. Only these two files are published.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::{package_version, root};

/// latest.json for one Windows setup.
pub fn latest(version: &str, notes: &str, signature: &str, pub_date: &str) -> serde_json::Value {
    let setup = format!("AchajaSetup-{version}.exe");
    json!({
        "version": version,
        "notes": notes,
        "pub_date": pub_date,
        "platforms": { "windows-x86_64": { "signature": signature.trim(), "url": format!("https://github.com/Banzamel/achaja-va/releases/download/v{version}/{setup}") } }
    })
}

pub fn write(bundle: Option<&str>) -> Result<(), String> {
    let version = package_version()?;
    let bundle: PathBuf = bundle.map(PathBuf::from).unwrap_or_else(|| {
        root()
            .join("src-tauri")
            .join("target")
            .join("release")
            .join("bundle")
            .join("nsis")
    });
    let built = bundle.join(format!("Achaja_{version}_x64-setup.exe"));
    let sig = PathBuf::from(format!("{}.sig", built.display()));
    if !built.exists() {
        return Err(format!("no installer at {}", built.display()));
    }
    if !sig.exists() {
        return Err(format!(
            "no signature at {} (build with createUpdaterArtifacts and TAURI_SIGNING_PRIVATE_KEY)",
            sig.display()
        ));
    }
    let out = root().join("release");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let setup = out.join(format!("AchajaSetup-{version}.exe"));
    std::fs::copy(&built, &setup).map_err(|e| format!("copy: {e}"))?;
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let manifest = latest(
        &version,
        &read(&root().join("release-notes.md")),
        &read(&sig),
        &chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
    );
    let text = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n";
    std::fs::write(out.join("latest.json"), text).map_err(|e| format!("latest.json: {e}"))?;
    let size = std::fs::metadata(&setup).map(|meta| meta.len()).unwrap_or(0);
    println!("release/ ready: AchajaSetup-{version}.exe ({size} bytes), latest.json");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn manifest_points_at_the_release_name() {
        let manifest = super::latest("0.17.0", "notes", " sig \n", "2026-11-28T10:00:00.000Z");
        assert_eq!(manifest["platforms"]["windows-x86_64"]["signature"], "sig");
        assert_eq!(
            manifest["platforms"]["windows-x86_64"]["url"],
            "https://github.com/Banzamel/achaja-va/releases/download/v0.17.0/AchajaSetup-0.17.0.exe"
        );
    }
}
