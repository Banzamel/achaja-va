//! macOS: Claude Code keeps its login in the login keychain, not in .credentials.json. The item
//! is "Claude Code-credentials", with the first 8 hex digits of the folder's SHA-256 appended when
//! CLAUDE_CONFIG_DIR is set (Achaja's own account). Read through `security`, the same tool Claude
//! Code writes it with, so macOS does not ask; the answer is kept for a short while.

use serde_json::Value;

const SERVICE: &str = "Claude Code-credentials";
const HASH_DIGITS: usize = 8;

/// The keychain item of the Claude Code folder in use.
pub fn service(config_dir: Option<&str>) -> String {
    use sha2::{Digest, Sha256};
    match config_dir {
        Some(dir) => {
            let hash = hex::encode(Sha256::digest(dir.as_bytes()));
            format!("{SERVICE}-{}", &hash[..HASH_DIGITS])
        }
        None => SERVICE.to_string(),
    }
}

/// The Claude Code items with a folder suffix in a `security dump-keychain` listing (names only:
/// the listing holds no secrets).
pub fn suffixed_items(listing: &str) -> Vec<String> {
    let marker = format!("\"svce\"<blob>=\"{SERVICE}-");
    let mut names: Vec<String> = listing
        .lines()
        .filter_map(|line| line.trim().strip_prefix(marker.as_str()))
        .filter_map(|rest| rest.strip_suffix('"'))
        .map(|suffix| format!("{SERVICE}-{suffix}"))
        .collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(target_os = "macos")]
fn security(args: &[&str]) -> Option<String> {
    std::process::Command::new("security")
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(target_os = "macos")]
fn read(name: &str) -> Value {
    security(&["find-generic-password", "-s", name, "-w"])
        .and_then(|text| serde_json::from_str::<Value>(text.trim()).ok())
        .unwrap_or(Value::Null)
}

/// The stored credentials ({"claudeAiOauth": ...}), Null when there are none. When the item of
/// the own folder is not under the expected name, the one Claude Code item with a suffix is
/// taken (there is one per CLAUDE_CONFIG_DIR, and Achaja's is the only one set) and remembered.
#[cfg(target_os = "macos")]
pub fn credentials() -> Value {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    const KEEP: Duration = Duration::from_secs(15);
    static CACHE: OnceLock<Mutex<Option<(Instant, String, Value)>>> = OnceLock::new();
    static FOUND: OnceLock<Mutex<Option<String>>> = OnceLock::new();

    let dir = std::env::var("CLAUDE_CONFIG_DIR").ok();
    let expected = service(dir.as_deref());
    let found = FOUND.get_or_init(Default::default);
    let name = found
        .lock()
        .ok()
        .and_then(|known| known.clone())
        .filter(|_| dir.is_some())
        .unwrap_or_else(|| expected.clone());
    let cache = CACHE.get_or_init(Default::default);
    if let Ok(cached) = cache.lock() {
        if let Some((at, cached_name, value)) = cached.as_ref() {
            if at.elapsed() < KEEP && *cached_name == name {
                return value.clone();
            }
        }
    }
    let mut value = read(&name);
    if value.is_null() && dir.is_some() {
        let items = security(&["dump-keychain"])
            .map(|listing| suffixed_items(&listing))
            .unwrap_or_default();
        if let [only] = items.as_slice() {
            value = read(only);
            if !value.is_null() {
                if let Ok(mut known) = found.lock() {
                    *known = Some(only.clone());
                }
            }
        }
    }
    if let Ok(mut cached) = cache.lock() {
        *cached = Some((Instant::now(), name, value.clone()));
    }
    value
}

#[cfg(not(target_os = "macos"))]
pub fn credentials() -> Value {
    Value::Null
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_suffixed_items_in_a_listing() {
        let listing = "keychain: \"/Users/a/Library/Keychains/login.keychain-db\"
    \"svce\"<blob>=\"Claude Code-credentials\"
    \"svce\"<blob>=\"Claude Code-credentials-1a2b3c4d\"
    \"svce\"<blob>=\"Other\"
";
        assert_eq!(suffixed_items(listing), ["Claude Code-credentials-1a2b3c4d"]);
    }

    #[test]
    fn names_the_item_of_the_folder() {
        assert_eq!(service(None), "Claude Code-credentials");
        let own = service(Some("/Users/a/Library/Application Support/Achaja/data/claude-account"));
        assert!(own.starts_with("Claude Code-credentials-"));
        assert_eq!(own.len(), SERVICE.len() + 1 + HASH_DIGITS);
    }
}
