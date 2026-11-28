//! The picture behind Achaja's glass panels: the generated night sky of the approved design
//! (drawn by the window, no file), the desktop wallpaper (read, never changed) or an image the
//! user picked. The window draws it shifted by its own place on the screen, so it looks
//! like the desktop shows through - without the icons and windows a real transparency would show
//! (Windows 10 has no Mica). Only the file the settings point at can be read through here.

use std::path::PathBuf;

use crate::config::Config;

pub const MODES: &[&str] = &["space", "wallpaper", "image", "solid"];

/// "space" (the design's sky), "wallpaper" (the desktop's), "image" (app.background_image) or
/// "solid".
pub fn mode(cfg: &Config) -> String {
    let m = cfg.str_or("app.background", "space");
    if MODES.contains(&m.as_str()) {
        m
    } else {
        "space".into()
    }
}

#[cfg(windows)]
fn desktop() -> Option<PathBuf> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETDESKWALLPAPER};
    let mut buf = [0u16; 1024];
    // SAFETY: the buffer is large enough (MAX_PATH-sized strings) and outlives the call.
    let ok = unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, buf.len() as u32, buf.as_mut_ptr().cast(), 0) };
    let len = buf.iter().position(|c| *c == 0).unwrap_or(0);
    let path = (ok != 0 && len > 0).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..len])));
    // a slideshow or a picture from a removed drive: Windows keeps the current one transcoded
    path.filter(|p| p.is_file()).or_else(|| {
        let p = PathBuf::from(std::env::var_os("APPDATA")?)
            .join("Microsoft")
            .join("Windows")
            .join("Themes")
            .join("TranscodedWallpaper");
        p.is_file().then_some(p)
    })
}

#[cfg(not(windows))]
fn desktop() -> Option<PathBuf> {
    None
}

/// The picture to show now, or None (solid background, or nothing to read).
pub fn current(cfg: &Config) -> Option<PathBuf> {
    match mode(cfg).as_str() {
        "image" => Some(PathBuf::from(cfg.str_or("app.background_image", ""))).filter(|p| p.is_file()),
        "wallpaper" => desktop(),
        _ => None,
    }
}

/// A stamp that changes when the picture does (path + modification time), so the window reloads
/// it only then.
pub fn stamp(path: &std::path::Path) -> String {
    format!("{}|{}", path.display(), crate::json::mtime(path))
}

/// The picture's bytes, at most 40 MB (a wallpaper is a few).
pub fn bytes(cfg: &Config) -> Option<Vec<u8>> {
    let path = current(cfg)?;
    if std::fs::metadata(&path).ok()?.len() > 40 * 1024 * 1024 {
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
        let cfg = Config::new(json!({"app": {"background": "image", "background_image": img.to_string_lossy()}}));
        assert_eq!(current(&cfg), Some(img.clone()));
        assert_eq!(bytes(&cfg), Some(b"jpg".to_vec()));
        assert_eq!(current(&Config::new(json!({"app": {"background": "solid"}}))), None);
        assert_eq!(mode(&Config::new(json!({"app": {"background": "neon"}}))), "space");
        assert_eq!(current(&Config::new(json!({}))), None, "the sky needs no file");
    }
}
