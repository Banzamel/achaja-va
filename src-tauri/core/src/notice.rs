//! Something new from the background - important mail, a meeting about to start, work news - as a
//! short line in the conversation, always, and as a desktop notification (a macOS notification,
//! a Windows toast) only while Achaja's window is not on the screen: minimized, hidden or not
//! running. Notices are never spoken; the window says whether it is on the screen in
//! state/window.json.

use serde_json::{json, Value};

use crate::paths::Paths;
use crate::state;

/// Written by the window when it is shown or hidden.
pub const WINDOW: &str = "window.json";

/// The window tells the background processes whether it is on the screen.
pub fn set_on_screen(paths: &Paths, visible: bool) {
    state::write(paths, WINDOW, &json!({ "visible": visible, "pid": std::process::id() }));
}

/// True while Achaja's window runs and is shown.
pub fn window_on_screen(paths: &Paths) -> bool {
    let window = state::read(paths, WINDOW);
    let pid = window["pid"].as_u64().map_or(0, |pid| pid as u32);
    window["visible"] == json!(true) && crate::process::pid_alive(pid)
}

fn icon(source: &str) -> &'static str {
    match source {
        "mail" => "✉️",
        "calendar" => "📅",
        "jira" => "🧩",
        "slack" => "💬",
        _ => "🔔",
    }
}

/// The line in the conversation: "📅 In 15 min: Daily — 09:00, Room 4".
pub fn line(alert: &Value) -> String {
    let source = alert["source"].as_str().unwrap_or("");
    let title = alert["title"].as_str().unwrap_or("").trim();
    let text = alert["text"].as_str().unwrap_or("").trim();
    let body = if text.is_empty() || text == title {
        title.to_string()
    } else {
        format!("{title} — {text}")
    };
    format!("{} {body}", icon(source))
}

/// The line in the conversation only (the rest of a burst, past the notifications shown).
pub fn note(paths: &Paths, alert: &Value) {
    crate::chat::append(paths, "note", &line(alert));
}

/// The desktop notification only, when the window is not on the screen.
pub fn push(paths: &Paths, alert: &Value) {
    if !window_on_screen(paths) {
        crate::news::toast::show(alert);
    }
}

/// Both: the line in the conversation and, away from the window, the notification.
pub fn post(paths: &Paths, alert: &Value) {
    note(paths, alert);
    push(paths, alert);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_with_an_icon_and_without_repeats() {
        let reminder = json!({"source": "calendar", "title": "Za 15 min: Daily", "text": "09:00, Sala 4"});
        assert_eq!(line(&reminder), "📅 Za 15 min: Daily — 09:00, Sala 4");
        let only = json!({"source": "mail", "title": "Ważny mail", "text": "Ważny mail"});
        assert_eq!(line(&only), "✉️ Ważny mail");
        assert_eq!(line(&json!({"title": "x"})), "🔔 x");
    }

    #[test]
    fn a_window_that_is_not_running_is_not_on_the_screen() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        std::fs::create_dir_all(paths.state()).unwrap();
        assert!(!window_on_screen(&paths));
        set_on_screen(&paths, true);
        assert!(window_on_screen(&paths), "this test process is alive");
        set_on_screen(&paths, false);
        assert!(!window_on_screen(&paths));
    }
}
