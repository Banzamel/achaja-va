//! "Mute" (for meetings): Achaja says nothing aloud at all (answers, reminders, the reply to its
//! name) and does not listen for its name either - everything stays in the conversation and typing
//! still works. Kept in state\voice_off.json so every process (hooks, watchers, jobs) sees it; the
//! listener learns it through its bridge.

use serde_json::json;

use crate::json::{now, read_json, write_json};
use crate::paths::Paths;

const FILE: &str = "voice_off.json";

pub fn is_muted(paths: &Paths) -> bool {
    read_json::<serde_json::Value>(&paths.state_file(FILE), json!({}))["on"]
        .as_bool()
        .unwrap_or(false)
}

/// Switched by the user; Mute also stops what is being said now. It replaced the "busy" switch,
/// so turning Mute off ends a busy the user once set (never the call detector's).
pub fn set(paths: &Paths, muted: bool) {
    let _ = write_json(&paths.state_file(FILE), &json!({ "on": muted, "at": now() }));
    if muted {
        crate::voice::speak::request_stop(paths);
        return;
    }
    let (busy, by_call, _) = crate::voice::busy::status(paths);
    if busy && !by_call {
        crate::voice::busy::set(paths, false);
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
        crate::voice::busy::set(&paths, true);
        set(&paths, false);
        assert!(!is_muted(&paths));
        assert!(
            !crate::voice::busy::is_busy(&paths),
            "the old busy switch ends with Mute"
        );
    }
}
