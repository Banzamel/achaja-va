//! The Vosk library into resources/vosk/, which the installer ships: for Windows libvosk.dll and
//! its MinGW runtime DLLs, on a Mac libvosk.dylib (universal, from Vosk's Python wheel: 0.3.45
//! has no macOS build). Downloaded once; the folder is git-ignored.

use std::io::{Cursor, Read};

use sha2::{Digest, Sha256};

use crate::root;

const VERSION: &str = "0.3.45";
const MAC_VERSION: &str = "0.3.44";
const MAC_WHEEL: &str = "https://files.pythonhosted.org/packages/44/19/5e8299237bc2005c3d155d3b48adba6fd6484465ad5c970302fc1d37947d/vosk-0.3.44-py3-none-macosx_10_6_universal2.whl";
/// The wheel's SHA-256 as PyPI lists it.
const MAC_WHEEL_SHA256: &str = "029d0b3d6a5cff874c575b8a5814a4cccfb37608cff52e846c02a8c67a882801";
/// The wheel's name for the library (the Python package loads it under this name).
const WHEEL_LIBRARY: &str = "libvosk.dyld";

/// The DLLs of a Vosk release zip: (file name, bytes).
pub fn dlls(zip_bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| format!("zip: {e}"))?;
    let mut out = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("zip: {e}"))?;
        let name = entry.name().rsplit(['/', '\\']).next().unwrap_or("").to_string();
        if !name.to_lowercase().ends_with(".dll") {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| format!("zip: {e}"))?;
        out.push((name, bytes));
    }
    Ok(out)
}

/// The library of the system xtask runs on (the installer is built on the system it is for).
pub fn fetch() -> Result<(), String> {
    if cfg!(target_os = "macos") {
        fetch_mac()
    } else {
        fetch_windows()
    }
}

fn download(url: &str) -> Result<Vec<u8>, String> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::blocking::Client::builder()
        .user_agent("achaja-xtask")
        .build()
        .map_err(|e| e.to_string())?;
    let response = client.get(url).send().map_err(|e| format!("{url}: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("{url}: HTTP {}", response.status()));
    }
    let bytes = response.bytes().map_err(|e| format!("{url}: {e}"))?;
    Ok(bytes.to_vec())
}

/// One file of a zip (a wheel is a zip) by the end of its name.
pub fn member(zip_bytes: &[u8], suffix: &str) -> Result<Vec<u8>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| format!("zip: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("zip: {e}"))?;
        if entry.name().ends_with(suffix) {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).map_err(|e| format!("zip: {e}"))?;
            return Ok(bytes);
        }
    }
    Err(format!("{suffix} not found in the archive"))
}

fn fetch_mac() -> Result<(), String> {
    let out = root().join("resources").join("vosk");
    if out.join("libvosk.dylib").exists() {
        println!("resources/vosk: libvosk {MAC_VERSION} already there");
        return Ok(());
    }
    let wheel = download(MAC_WHEEL)?;
    let digest: String = Sha256::digest(&wheel)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if digest != MAC_WHEEL_SHA256 {
        return Err(format!("{MAC_WHEEL}: checksum {digest} is not the one PyPI lists"));
    }
    let library = member(&wheel, WHEEL_LIBRARY)?;
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    std::fs::write(out.join("libvosk.dylib"), library).map_err(|e| format!("libvosk.dylib: {e}"))?;
    println!("resources/vosk: libvosk.dylib of Vosk {MAC_VERSION}");
    Ok(())
}

fn fetch_windows() -> Result<(), String> {
    let out = root().join("resources").join("vosk");
    if out.join("libvosk.dll").exists() {
        println!("resources/vosk: libvosk {VERSION} already there");
        return Ok(());
    }
    let url = format!("https://github.com/alphacep/vosk-api/releases/download/v{VERSION}/vosk-win64-{VERSION}.zip");
    let bytes = download(&url)?;
    let files = dlls(&bytes)?;
    if !files.iter().any(|(name, _)| name == "libvosk.dll") {
        return Err("libvosk.dll not found in the archive".into());
    }
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    for (name, data) in &files {
        std::fs::write(out.join(name), data).map_err(|e| format!("{name}: {e}"))?;
    }
    println!("resources/vosk: {} DLLs of Vosk {VERSION}", files.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    #[test]
    fn takes_only_the_dlls() {
        let mut buffer = Vec::new();
        {
            let mut zip = zip::ZipWriter::new(std::io::Cursor::new(&mut buffer));
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file("vosk-win64/libvosk.dll", options).unwrap();
            zip.write_all(b"dll").unwrap();
            zip.start_file("vosk-win64/README", options).unwrap();
            zip.write_all(b"text").unwrap();
            zip.finish().unwrap();
        }
        let files = super::dlls(&buffer).unwrap();
        assert_eq!(files, vec![("libvosk.dll".to_string(), b"dll".to_vec())]);
        assert_eq!(super::member(&buffer, "/README").unwrap(), b"text");
    }
}
