//! The Vosk library for Windows (libvosk.dll and its MinGW runtime DLLs) into resources/vosk/,
//! which the installer ships. Downloaded once; the folder is git-ignored.

use std::io::{Cursor, Read};

use crate::root;

const VERSION: &str = "0.3.45";

/// The DLLs of a Vosk release zip: (file name, bytes).
pub fn dlls(zip_bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes)).map_err(|e| format!("zip: {e}"))?;
    let mut out = Vec::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i).map_err(|e| format!("zip: {e}"))?;
        let name = f.name().rsplit(['/', '\\']).next().unwrap_or("").to_string();
        if !name.to_lowercase().ends_with(".dll") {
            continue;
        }
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes).map_err(|e| format!("zip: {e}"))?;
        out.push((name, bytes));
    }
    Ok(out)
}

pub fn fetch() -> Result<(), String> {
    let out = root().join("resources").join("vosk");
    if out.join("libvosk.dll").exists() {
        println!("resources/vosk: libvosk {VERSION} already there");
        return Ok(());
    }
    let _ = rustls::crypto::ring::default_provider().install_default();
    let url = format!("https://github.com/alphacep/vosk-api/releases/download/v{VERSION}/vosk-win64-{VERSION}.zip");
    let client = reqwest::blocking::Client::builder()
        .user_agent("achaja-xtask")
        .build()
        .map_err(|e| e.to_string())?;
    let res = client.get(&url).send().map_err(|e| format!("{url}: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("{url}: HTTP {}", res.status()));
    }
    let bytes = res.bytes().map_err(|e| format!("{url}: {e}"))?;
    let files = dlls(&bytes)?;
    if !files.iter().any(|(n, _)| n == "libvosk.dll") {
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
        let mut buf = Vec::new();
        {
            let mut z = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            z.start_file("vosk-win64/libvosk.dll", opts).unwrap();
            z.write_all(b"dll").unwrap();
            z.start_file("vosk-win64/README", opts).unwrap();
            z.write_all(b"text").unwrap();
            z.finish().unwrap();
        }
        let files = super::dlls(&buf).unwrap();
        assert_eq!(files, vec![("libvosk.dll".to_string(), b"dll".to_vec())]);
    }
}
