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

/// The stored credentials ({"claudeAiOauth": ...}), Null when there are none.
#[cfg(target_os = "macos")]
pub fn credentials() -> Value {
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    const KEEP: Duration = Duration::from_secs(15);
    static CACHE: OnceLock<Mutex<Option<(Instant, String, Value)>>> = OnceLock::new();

    let dir = std::env::var("CLAUDE_CONFIG_DIR").ok();
    let name = service(dir.as_deref());
    let cache = CACHE.get_or_init(Default::default);
    if let Ok(cached) = cache.lock() {
        if let Some((at, cached_name, value)) = cached.as_ref() {
            if at.elapsed() < KEEP && *cached_name == name {
                return value.clone();
            }
        }
    }
    let value = std::process::Command::new("security")
        .args(["find-generic-password", "-s", &name, "-w"])
        .stdin(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            serde_json::from_slice::<Value>(String::from_utf8_lossy(&output.stdout).trim().as_bytes()).ok()
        })
        .unwrap_or(Value::Null);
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
    fn names_the_item_of_the_folder() {
        assert_eq!(service(None), "Claude Code-credentials");
        let own = service(Some("/Users/a/Library/Application Support/Achaja/data/claude-account"));
        assert!(own.starts_with("Claude Code-credentials-"));
        assert_eq!(own.len(), SERVICE.len() + 1 + HASH_DIGITS);
    }
}
