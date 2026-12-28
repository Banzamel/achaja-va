//! Something new from the background - important mail, a meeting about to start, work news - as a
//! message in the conversation (the user can reply to it in its thread), always, and as a desktop
//! notification (a macOS notification, a Windows toast) only while Achaja's window is not on the
//! screen: minimized, hidden or not running. The window says whether it is on the screen in
//! state/window.json; what is worth saying aloud is said only then.

use serde_json::{json, Value};

use crate::chat::{self, ChatLine};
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

/// The message in the conversation: the title is who or what it is from, the text what it says.
pub fn line(alert: &Value) -> ChatLine {
    let field = |name: &str| alert[name].as_str().unwrap_or("").trim().to_string();
    let (title, text) = (field("title"), field("text"));
    let body = if text.is_empty() { &title } else { &text };
    ChatLine {
        source: field("source"),
        original: field("original"),
        url: field("url"),
        origin_id: field("id"),
        thread: field("thread"),
        title: title.clone(),
        ..ChatLine::new(chat::NOTICE, body)
    }
}

/// The message in the conversation only (the rest of a burst, past the notifications shown).
pub fn note(paths: &Paths, alert: &Value) {
    let line = line(alert);
    if !line.text.is_empty() {
        chat::add(paths, &line);
    }
}

/// Said aloud only while the window is on the screen (away from it the notifications say it),
/// inside `hours` (empty = always) and never while the user talks to Achaja.
pub fn say(paths: &Paths, hours: &str, text: &str) {
    let in_hours = hours.trim().is_empty() || crate::mail::watch::announce::inside(hours, chrono::Local::now().time());
    if in_hours && window_on_screen(paths) && !state::user_busy(paths) {
        state::set_last_voice(paths, text);
        crate::voice::speak::say(paths, text);
    }
}

/// The desktop notification only, when the window is not on the screen.
pub fn push(paths: &Paths, alert: &Value) {
    if !window_on_screen(paths) {
        crate::news::toast::show(alert);
    }
}

/// Both: the message in the conversation and, away from the window, the notification.
pub fn post(paths: &Paths, alert: &Value) {
    note(paths, alert);
    push(paths, alert);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_is_a_message_from_its_source() {
        let slack = line(&json!({"source": "slack", "id": "C1:2", "title": "Slack: Ola", "text": "Pyta o urlop"}));
        assert_eq!(
            (slack.role.as_str(), slack.source.as_str(), slack.origin_id.as_str()),
            (chat::NOTICE, "slack", "C1:2")
        );
        assert_eq!(
            (slack.title.as_str(), slack.text.as_str()),
            ("Slack: Ola", "Pyta o urlop")
        );
        assert_eq!(line(&json!({"title": "x"})).text, "x");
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
