//! macOS: the desktop's picture. First the wallpaper store of macOS 14+ (a picture file, an
//! aerial - a moving wallpaper such as the sea - of which one still frame is taken, or a system
//! wallpaper by its name), then AppKit's own answer, then System Events (macOS asks once whether
//! Achaja may ask it). What WebKit may not draw (HEIC, a video) is
//! turned into a JPEG in state\wallpaper with the system's own tools. Each search is described
//! for the Log tab (super::note), as it can only be checked on the user's Mac.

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
const SYSTEM_PICTURES: &str = "/System/Library/Desktop Pictures";
/// AppKit's desktop picture of the main screen, asked through JavaScript for Automation.
const APPKIT_ASK: &str =
    "ObjC.import('AppKit'); $.NSWorkspace.sharedWorkspace.desktopImageURLForScreen($.NSScreen.mainScreen).path.js";
const DRAWN_AS_IS: [&str; 3] = ["jpg", "jpeg", "png"];
/// Width of the still made from a video or HEIC (a 5K screen), as a JPEG a few MB big.
const STILL_PIXELS: &str = "5120";
const STILL_QUALITY: &str = "88";
/// Names the log shows of those the store has.
const LISTED: usize = 3;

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
    let mut steps = Vec::new();
    let path = from_store(&mut steps)
        .or_else(|| from_appkit(&mut steps))
        .or_else(|| from_system_events(&mut steps))
        .and_then(|source| drawable(&source, &mut steps));
    super::note(format!("Tapeta: {}", steps.join(" · ")));
    if let Ok(mut last) = LAST.lock() {
        *last = Some((Instant::now(), path.clone()));
    }
    path
}

fn from_store(steps: &mut Vec<String>) -> Option<PathBuf> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        steps.push("brak HOME".into());
        return None;
    };
    let bytes = match std::fs::read(home.join(STORE)) {
        Ok(bytes) => bytes,
        Err(error) => {
            steps.push(format!("magazyn macOS nieczytelny ({error})"));
            return None;
        }
    };
    let choice = super::store::read(&bytes);
    let picture = choice.files.iter().map(PathBuf::from).find(|path| path.is_file());
    let found = picture
        .or_else(|| choice.aerials.iter().find_map(|id| aerial_video(id)))
        .or_else(|| system_picture(&choice.providers));
    match &found {
        Some(path) => steps.push(format!("magazyn macOS: {}", path.display())),
        None => steps.push(format!(
            "magazyn macOS bez pliku (pliki: {}; identyfikatory: {}; rodzaje: {})",
            listed(&choice.files),
            choice.aerials.len(),
            listed(&choice.providers)
        )),
    }
    found
}

/// A system wallpaper named in the store, found by its name among the system's pictures.
fn system_picture(providers: &[String]) -> Option<PathBuf> {
    let names: Vec<String> = std::fs::read_dir(SYSTEM_PICTURES)
        .ok()?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    let name = super::system::picture_named(providers, &names)?;
    Some(Path::new(SYSTEM_PICTURES).join(name)).filter(|path| path.is_file())
}

/// What AppKit says the main screen shows (no permission needed, unlike System Events).
fn from_appkit(steps: &mut Vec<String>) -> Option<PathBuf> {
    let output = Command::new("osascript")
        .args(["-l", "JavaScript", "-e", APPKIT_ASK])
        .stdin(Stdio::null())
        .output();
    let answer = match output {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout).trim().to_string(),
        Ok(output) => String::from_utf8_lossy(&output.stderr).trim().to_string(),
        Err(error) => error.to_string(),
    };
    let path = PathBuf::from(&answer);
    let found = path.is_file().then_some(path);
    steps.push(format!("AppKit: {answer}"));
    found
}

fn listed(items: &[String]) -> String {
    if items.is_empty() {
        return "0".into();
    }
    items.iter().take(LISTED).cloned().collect::<Vec<_>>().join(", ")
}

fn aerial_video(id: &str) -> Option<PathBuf> {
    std::fs::read_dir(AERIALS)
        .ok()?
        .flatten()
        .map(|quality| quality.path().join(format!("{id}.mov")))
        .find(|video| video.is_file())
}

fn from_system_events(steps: &mut Vec<String>) -> Option<PathBuf> {
    let output = Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to get picture of current desktop",
        ])
        .stdin(Stdio::null())
        .output();
    let output = match output {
        Ok(output) if output.status.success() => output,
        Ok(output) => {
            let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
            steps.push(format!("System Events: {error}"));
            return None;
        }
        Err(error) => {
            steps.push(format!("System Events: {error}"));
            return None;
        }
    };
    let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    steps.push(format!("System Events: {}", path.display()));
    path.is_file().then_some(path)
}

/// The picture as the window can draw it: as it is, or a JPEG still made once per version.
fn drawable(source: &Path, steps: &mut Vec<String>) -> Option<PathBuf> {
    let extension = source.extension()?.to_string_lossy().to_lowercase();
    if DRAWN_AS_IS.contains(&extension.as_str()) {
        return Some(source.to_path_buf());
    }
    let folder = crate::paths::paths().state_file("wallpaper");
    let name = hex::encode(<sha2::Sha256 as sha2::Digest>::digest(super::stamp(source).as_bytes()));
    let still = folder.join(format!("{}.jpg", &name[..16]));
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
    if !made {
        steps.push(format!("nie udalo sie zrobic obrazu z {}", source.display()));
    }
    made.then_some(still)
}

fn picture_still(source: &Path, still: &Path) -> bool {
    Command::new("sips")
        .args([
            "-s",
            "format",
            "jpeg",
            "-s",
            "formatOptions",
            STILL_QUALITY,
            "-Z",
            STILL_PIXELS,
        ])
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

/// Quick Look makes a still of a video as <file name>.png in the folder; it becomes the JPEG.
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
    let Some(made) = source
        .file_name()
        .map(|name| folder.join(format!("{}.png", name.to_string_lossy())))
    else {
        return false;
    };
    let converted = done && made.is_file() && picture_still(&made, still);
    let _ = std::fs::remove_file(&made);
    converted
}
