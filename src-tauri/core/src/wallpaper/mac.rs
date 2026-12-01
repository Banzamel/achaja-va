//! macOS: the desktop's picture. First the wallpaper store of macOS 14+ (a picture file, or an
//! aerial - a moving wallpaper such as the sea - of which one still frame is taken), then System
//! Events (macOS asks once whether Achaja may ask it). What WebKit may not draw (HEIC, a video) is
//! turned into a PNG in state\wallpaper with the system's own tools.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The window asks every minute; a found picture is kept longer than a miss.
const KEEP: Duration = Duration::from_secs(300);
const RETRY: Duration = Duration::from_secs(30);
const STORE: &str = "Library/Application Support/com.apple.wallpaper/Store/Index.plist";
/// Where macOS keeps the aerials' videos (one folder per quality).
const AERIALS: &str = "/Library/Application Support/com.apple.idleassetsd/Customer";
const DRAWN_AS_IS: [&str; 3] = ["jpg", "jpeg", "png"];
/// Width of the still made from a video or HEIC (a 5K screen).
const STILL_PIXELS: &str = "5120";

pub fn desktop() -> Option<PathBuf> {
    static LAST: Mutex<Option<(Instant, Option<PathBuf>)>> = Mutex::new(None);
    if let Ok(last) = LAST.lock() {
        if let Some((at, path)) = last.as_ref() {
            let keep = if path.is_some() { KEEP } else { RETRY };
            if at.elapsed() < keep {
                return path.clone();
            }
        }
    }
    let path = from_store()
        .or_else(from_system_events)
        .and_then(|source| drawable(&source));
    if let Ok(mut last) = LAST.lock() {
        *last = Some((Instant::now(), path.clone()));
    }
    path
}

fn from_store() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let choice = super::store::read(&std::fs::read(home.join(STORE)).ok()?);
    let picture = choice.files.iter().map(PathBuf::from).find(|path| path.is_file());
    picture.or_else(|| choice.aerials.iter().find_map(|id| aerial_video(id)))
}

fn aerial_video(id: &str) -> Option<PathBuf> {
    std::fs::read_dir(AERIALS)
        .ok()?
        .flatten()
        .map(|quality| quality.path().join(format!("{id}.mov")))
        .find(|video| video.is_file())
}

fn from_system_events() -> Option<PathBuf> {
    let output = Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to get picture of current desktop",
        ])
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    Some(PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())).filter(|path| path.is_file())
}

/// The picture as the window can draw it: as it is, or a PNG still made once per version.
fn drawable(source: &Path) -> Option<PathBuf> {
    let extension = source.extension()?.to_string_lossy().to_lowercase();
    if DRAWN_AS_IS.contains(&extension.as_str()) {
        return Some(source.to_path_buf());
    }
    let folder = crate::paths::paths().state_file("wallpaper");
    let name = hex::encode(<sha2::Sha256 as sha2::Digest>::digest(super::stamp(source).as_bytes()));
    let still = folder.join(format!("{}.png", &name[..16]));
    if still.is_file() {
        return Some(still);
    }
    let _ = std::fs::remove_dir_all(&folder); // the still of the previous wallpaper
    std::fs::create_dir_all(&folder).ok()?;
    let made = if extension == "mov" {
        video_still(source, &folder, &still)
    } else {
        picture_still(source, &still)
    };
    made.then_some(still)
}

fn picture_still(source: &Path, still: &Path) -> bool {
    Command::new("sips")
        .args(["-s", "format", "png", "-Z", STILL_PIXELS])
        .arg(source)
        .arg("--out")
        .arg(still)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
        && still.is_file()
}

/// Quick Look makes a still of a video as <file name>.png in the folder.
fn video_still(source: &Path, folder: &Path, still: &Path) -> bool {
    let done = Command::new("qlmanage")
        .args(["-t", "-s", STILL_PIXELS, "-o"])
        .arg(folder)
        .arg(source)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    let made = source
        .file_name()
        .map(|name| folder.join(format!("{}.png", name.to_string_lossy())));
    done && made.is_some_and(|made| std::fs::rename(made, still).is_ok())
}
