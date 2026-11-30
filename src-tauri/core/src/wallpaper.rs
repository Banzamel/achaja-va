//! The picture behind Achaja's glass panels: the generated night sky of the approved design
//! (drawn by the window, no file), the desktop wallpaper (read, never changed) or an image the
//! user picked. The window draws it shifted by its own place on the screen, so it looks
//! like the desktop shows through - without the icons and windows a real transparency would show
//! (Windows 10 has no Mica). Only the file the settings point at can be read through here.

use std::path::PathBuf;

use crate::config::Config;

pub const MODES: &[&str] = &["space", "wallpaper", "clear", "image", "solid"];
/// A wallpaper is a few MB; anything far bigger is not worth sending to the window.
const MAX_BYTES: u64 = 40 * 1024 * 1024;

/// "space" (the design's sky), "wallpaper" (the desktop's, blurred), "clear" (the desktop's as it
/// is), "image" (app.background_image) or "solid".
pub fn mode(config: &Config) -> String {
    let chosen = config.str_or("app.background", "space");
    if MODES.contains(&chosen.as_str()) {
        chosen
    } else {
        "space".into()
    }
}

#[cfg(windows)]
fn desktop() -> Option<PathBuf> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETDESKWALLPAPER};
    let mut buffer = [0u16; 1024];
    // SAFETY: the buffer is large enough (MAX_PATH-sized strings) and outlives the call.
    let ok = unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, buffer.len() as u32, buffer.as_mut_ptr().cast(), 0) };
    let len = buffer.iter().position(|c| *c == 0).unwrap_or(0);
    let path = (ok != 0 && len > 0).then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..len])));
    // a slideshow or a picture from a removed drive: Windows keeps the current one transcoded
    path.filter(|path| path.is_file()).or_else(|| {
        let transcoded = PathBuf::from(std::env::var_os("APPDATA")?)
            .join("Microsoft")
            .join("Windows")
            .join("Themes")
            .join("TranscodedWallpaper");
        transcoded.is_file().then_some(transcoded)
    })
}

/// macOS: System Events knows the current desktop's picture (macOS asks once whether Achaja may
/// ask it). Kept a few minutes: the window asks every minute.
#[cfg(target_os = "macos")]
fn desktop() -> Option<PathBuf> {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    const KEEP: Duration = Duration::from_secs(300);
    static LAST: Mutex<Option<(Instant, Option<PathBuf>)>> = Mutex::new(None);
    if let Ok(last) = LAST.lock() {
        if let Some((_, path)) = last.as_ref().filter(|(at, _)| at.elapsed() < KEEP) {
            return path.clone();
        }
    }
    let path = std::process::Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to get picture of current desktop",
        ])
        .stdin(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()))
        .filter(|path| path.is_file());
    if let Ok(mut last) = LAST.lock() {
        *last = Some((Instant::now(), path.clone()));
    }
    path
}

#[cfg(not(any(windows, target_os = "macos")))]
fn desktop() -> Option<PathBuf> {
    None
}

/// The picture to show now, or None (solid background, or nothing to read).
pub fn current(config: &Config) -> Option<PathBuf> {
    match mode(config).as_str() {
        "image" => Some(PathBuf::from(config.str_or("app.background_image", ""))).filter(|path| path.is_file()),
        "wallpaper" | "clear" => desktop(),
        _ => None,
    }
}

/// A stamp that changes when the picture does (path + modification time), so the window reloads
/// it only then.
pub fn stamp(path: &std::path::Path) -> String {
    format!("{}|{}", path.display(), crate::json::mtime(path))
}

/// The picture's bytes, at most 40 MB (a wallpaper is a few).
pub fn bytes(config: &Config) -> Option<Vec<u8>> {
    let path = current(config)?;
    if std::fs::metadata(&path).ok()?.len() > MAX_BYTES {
        return None;
    }
    std::fs::read(path).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn modes_and_the_picked_image() {
        let dir = tempfile::tempdir().unwrap();
        let img = dir.path().join("tlo.jpg");
        std::fs::write(&img, b"jpg").unwrap();
        let config = Config::new(json!({"app": {"background": "image", "background_image": img.to_string_lossy()}}));
        assert_eq!(current(&config), Some(img.clone()));
        assert_eq!(bytes(&config), Some(b"jpg".to_vec()));
        assert_eq!(current(&Config::new(json!({"app": {"background": "solid"}}))), None);
        assert_eq!(mode(&Config::new(json!({"app": {"background": "neon"}}))), "space");
        assert_eq!(mode(&Config::new(json!({"app": {"background": "clear"}}))), "clear");
        assert_eq!(current(&Config::new(json!({}))), None, "the sky needs no file");
    }
}
