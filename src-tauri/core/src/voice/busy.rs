//! "Busy" (e.g. during a call): Achaja keeps listening and working, but says nothing by itself -
//! mail reports, work news, reminders, "still working", job summaries and warnings become notes
//! in the conversation instead. Answers to the user's own command are still spoken (that is the
//! user's permission). Kept in state\busy.json so every process (hooks, watchers, jobs) sees it.

use serde_json::json;

use crate::json::{now, read_json, write_json};
use crate::paths::Paths;

const FILE: &str = "busy.json";
/// The user's own prompt (dictated or typed, not scheduled, not a task notice) - the turn it
/// starts may answer aloud even while busy.
pub const USER_TURN: &str = "user_turn.json";
/// A user turn older than this no longer counts as permission to speak.
const TURN_TTL: f64 = 30.0 * 60.0;

pub fn is_busy(paths: &Paths) -> bool {
    read_json::<serde_json::Value>(&paths.state_file(FILE), json!({}))["on"]
        .as_bool()
        .unwrap_or(false)
}

/// Switched by the user: stays until the user switches it back.
pub fn set(paths: &Paths, on: bool) {
    let _ = write_json(
        &paths.state_file(FILE),
        &json!({ "on": on, "auto": false, "at": now() }),
    );
}

/// The call detector's view (calls.rs): on while another program records, off again after it -
/// but never over the user's own choice. Returns Some(new state) when it changed.
pub fn follow_call(paths: &Paths, call: Option<&str>) -> Option<bool> {
    let saved: serde_json::Value = read_json(&paths.state_file(FILE), json!({}));
    let (on, auto) = (
        saved["on"].as_bool().unwrap_or(false),
        saved["auto"].as_bool().unwrap_or(false),
    );
    match call {
        Some(app) if !on => {
            let _ = write_json(
                &paths.state_file(FILE),
                &json!({ "on": true, "auto": true, "app": app, "at": now() }),
            );
            Some(true)
        }
        None if on && auto => {
            let _ = write_json(
                &paths.state_file(FILE),
                &json!({ "on": false, "auto": false, "at": now() }),
            );
            Some(false)
        }
        _ => None,
    }
}

/// (busy, set by the call detector, the program in the call).
pub fn status(paths: &Paths) -> (bool, bool, String) {
    let saved: serde_json::Value = read_json(&paths.state_file(FILE), json!({}));
    (
        saved["on"].as_bool().unwrap_or(false),
        saved["auto"].as_bool().unwrap_or(false),
        saved["app"].as_str().unwrap_or("").to_string(),
    )
}

/// The current turn was started by the user, so its answer may be spoken.
pub fn user_turn(paths: &Paths) -> bool {
    let turn: serde_json::Value = read_json(&paths.state_file(USER_TURN), json!({}));
    let fresh = now() - turn["at"].as_f64().unwrap_or(0.0) < TURN_TTL;
    turn["user"].as_bool().unwrap_or(false) && fresh
}

pub fn mark_turn(paths: &Paths, user: bool) {
    let _ = write_json(&paths.state_file(USER_TURN), &json!({ "user": user, "at": now() }));
}

/// What a silenced sentence becomes: a short note, so nothing is lost.
pub fn note(paths: &Paths, text: &str) {
    let text = text.trim();
    if !text.is_empty() {
        crate::chat::append(paths, "note", &format!("🔇 {text}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_and_user_turns() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        assert!(!is_busy(&paths));
        set(&paths, true);
        assert!(is_busy(&paths));
        assert!(!user_turn(&paths));
        mark_turn(&paths, true);
        assert!(user_turn(&paths));
        mark_turn(&paths, false);
        assert!(!user_turn(&paths));
        // a call never ends the user's own "busy"
        assert_eq!(follow_call(&paths, None), None);
        assert!(is_busy(&paths));
        set(&paths, false);
        assert_eq!(follow_call(&paths, Some("zoom.exe")), Some(true));
        assert_eq!(status(&paths), (true, true, "zoom.exe".to_string()));
        assert_eq!(follow_call(&paths, Some("zoom.exe")), None);
        assert_eq!(follow_call(&paths, None), Some(false));
        assert!(!is_busy(&paths));
    }
}
