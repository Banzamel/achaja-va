//! The small state files in data\state through which Achaja's processes talk to each other:
//! the window and its listener, the Claude session hooks, speech, mail and background jobs.
//! The same names and shapes as in the Python versions, so nothing is lost on update.

use serde_json::{json, Value};

use crate::json::{now, num, read_json, read_text, remove, write_json, write_text};
use crate::paths::Paths;
use crate::process::pid_alive;

pub const WORK: &str = "achaja_state.json"; // {state: idle|busy|waiting, since, kind}
pub const APPROVAL: &str = "approval.json"; // the gate's yes for one turn
pub const THREAD: &str = "thread.json"; // {id}: the thread this turn answers in (none: the main conversation)
pub const FOLLOWUP: &str = "followup.json"; // Achaja asked a question: listen after speaking
pub const SPEECH_DONE: &str = "speech_done.json";
pub const TTS_PID: &str = "tts.pid";
pub const TTS_STOP: &str = "tts_stop.json";
pub const RECORDING: &str = "recording.json";
pub const CLEARED: &str = "cleared.json"; // the session's last /clear (SessionStart hook)
                                          // "Check now" on the Today column: the calendar and the work news are read at the next tick
                                          // instead of waiting for their interval (one read on request costs less than reading more often)
pub const CALENDAR_REFRESH: &str = "calendar_refresh.json";
pub const NEWS_REFRESH: &str = "news_refresh.json";
pub const VOICE_OUTPUT: &str = "voice_output.json";
pub const LAST_VOICE: &str = "last_voice.txt";
pub const LISTENER: &str = "listener.json";
pub const APP: &str = "app.json";
pub const SHOW_FLAG: &str = "app_show.json"; // a second start asks the running window to show
pub const SETTINGS_FLAG: &str = "app_settings.json"; // ... or to open its settings
pub const UPDATE_REQUEST: &str = "update_request.json"; // "achaja update install" from the session
pub const SPEAK_ERROR: &str = "speak_error.txt";

/// How long (seconds) a recording, an awaited answer or a busy session counts as the user still
/// being there; a stamp older than that is a leftover of a crash.
const RECORDING_GRACE: f64 = 150.0;
const FOLLOWUP_GRACE: f64 = 300.0;
const WORK_GRACE: f64 = 1200.0;

pub fn read(paths: &Paths, name: &str) -> Value {
    read_json(&paths.state_file(name), Value::Null)
}

pub fn write(paths: &Paths, name: &str, value: &Value) {
    let _ = write_json(&paths.state_file(name), value);
}

pub fn stamp(paths: &Paths, name: &str) {
    write(paths, name, &json!({ "at": now() }));
}

pub fn clear(paths: &Paths, name: &str) {
    remove(&paths.state_file(name));
}

pub fn at(paths: &Paths, name: &str) -> f64 {
    num(&read(paths, name), "at")
}

/// What the Achaja session does: "idle", "busy" or "waiting", and since when.
pub fn set_work(paths: &Paths, state: &str, kind: Option<&str>) {
    let mut value = json!({ "state": state, "since": now() });
    if let Some(kind) = kind {
        value["kind"] = json!(kind);
    }
    write(paths, WORK, &value);
}

pub fn work(paths: &Paths) -> (String, f64, String) {
    let work = read(paths, WORK);
    let state = work.get("state").and_then(Value::as_str).unwrap_or("idle").to_string();
    let kind = work.get("kind").and_then(Value::as_str).unwrap_or("").to_string();
    (state, num(&work, "since"), kind)
}

/// A speech process is playing (its PID is in tts.pid).
pub fn speaking(paths: &Paths) -> bool {
    read_text(&paths.state_file(TTS_PID))
        .and_then(|text| text.trim().parse::<u32>().ok())
        .map(pid_alive)
        .unwrap_or(false)
}

pub fn set_last_voice(paths: &Paths, text: &str) {
    let _ = write_text(&paths.state_file(LAST_VOICE), text);
}

/// The user is talking to Achaja (speech, recording, an answer awaited or work in progress):
/// background reports wait.
pub fn user_busy(paths: &Paths) -> bool {
    let now = now();
    let recording = now - at(paths, RECORDING) < RECORDING_GRACE;
    let awaiting_answer = now - at(paths, FOLLOWUP) < FOLLOWUP_GRACE;
    if speaking(paths) || recording || awaiting_answer {
        return true;
    }
    let (state, since, _) = work(paths);
    (state == "busy" || state == "waiting") && now - since < WORK_GRACE
}
