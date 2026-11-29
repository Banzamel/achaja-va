//! The release files: the signed NSIS setup copied into release/ under its release name
//! (AchajaSetup-<version>.exe - the name the Python versions' updater looks for, so they update
//! straight into this installer) and latest.json for the Tauri updater, with the setup's minisign
//! signature inside it. On a Mac: Achaja-<version>.dmg, the signed update Achaja-<version>.app.tar.gz
//! and mac.json, the two macOS entries the release job adds to latest.json.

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
        "platforms": { "windows-x86_64": { "signature": signature.trim(), "url": release_url(version, &setup) } }
    })
}

fn release_url(version: &str, file: &str) -> String {
    format!("https://github.com/Banzamel/achaja-va/releases/download/v{version}/{file}")
}

/// The macOS entries of latest.json: one universal app for Apple silicon and Intel.
pub fn mac_platforms(version: &str, signature: &str) -> serde_json::Value {
    let entry =
        json!({ "signature": signature.trim(), "url": release_url(version, &format!("Achaja-{version}.app.tar.gz")) });
    json!({ "darwin-aarch64": entry, "darwin-x86_64": entry })
}

/// release/ from a universal macOS build (the bundle folder of target/universal-apple-darwin).
pub fn write_mac(bundle: Option<&str>) -> Result<(), String> {
    let version = package_version()?;
    let bundle: PathBuf = bundle.map(PathBuf::from).unwrap_or_else(|| {
        root()
            .join("src-tauri")
            .join("target")
            .join("universal-apple-darwin")
            .join("release")
            .join("bundle")
    });
    let dmg = bundle.join("dmg").join(format!("Achaja_{version}_universal.dmg"));
    let update = bundle.join("macos").join("Achaja.app.tar.gz");
    let sig = bundle.join("macos").join("Achaja.app.tar.gz.sig");
    for file in [&dmg, &update, &sig] {
        if !file.exists() {
            return Err(format!("missing {}", file.display()));
        }
    }
    let out = root().join("release");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let copy = |from: &Path, name: String| std::fs::copy(from, out.join(name)).map_err(|e| format!("copy: {e}"));
    copy(&dmg, format!("Achaja-{version}.dmg"))?;
    copy(&update, format!("Achaja-{version}.app.tar.gz"))?;
    let signature = std::fs::read_to_string(&sig).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&mac_platforms(&version, &signature)).map_err(|e| e.to_string())?
        + "
";
    std::fs::write(out.join("mac.json"), text).map_err(|e| format!("mac.json: {e}"))?;
    println!("release/ ready: Achaja-{version}.dmg, Achaja-{version}.app.tar.gz, mac.json");
    Ok(())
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
    fn mac_entries_share_the_universal_app() {
        let platforms = super::mac_platforms(
            "0.17.0", "sig
",
        );
        assert_eq!(platforms["darwin-aarch64"], platforms["darwin-x86_64"]);
        assert_eq!(
            platforms["darwin-aarch64"]["url"],
            "https://github.com/Banzamel/achaja-va/releases/download/v0.17.0/Achaja-0.17.0.app.tar.gz"
        );
    }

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
