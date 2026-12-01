//! "Voice off": Achaja says nothing aloud at all (answers, reminders, the reply to its name) and
//! everything stays in the conversation; unlike "busy", which still speaks answers to the user's
//! own commands. Kept in state\voice_off.json so every process (hooks, watchers, jobs) sees it.

use serde_json::json;

use crate::json::{now, read_json, write_json};
use crate::paths::Paths;

const FILE: &str = "voice_off.json";

pub fn is_muted(paths: &Paths) -> bool {
    read_json::<serde_json::Value>(&paths.state_file(FILE), json!({}))["on"]
        .as_bool()
        .unwrap_or(false)
}

/// Switched by the user; turning the voice off also stops what is being said now.
pub fn set(paths: &Paths, muted: bool) {
    let _ = write_json(&paths.state_file(FILE), &json!({ "on": muted, "at": now() }));
    if muted {
        crate::voice::speak::request_stop(paths);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_the_switch() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        assert!(!is_muted(&paths));
        set(&paths, true);
        assert!(is_muted(&paths));
        set(&paths, false);
        assert!(!is_muted(&paths));
    }
}
