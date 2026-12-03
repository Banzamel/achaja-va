//! UserPromptSubmit and Notification hooks (only in the Achaja session). A prompt: the state
//! becomes "busy", the gate's approval for this turn is written, and a short "I'm on it" is
//! spoken (a background task's notification only becomes busy and a note in the chat). A
//! notification that Claude waits at the computer: it is said aloud and the state becomes
//! "waiting" (the listener then does not say "still working"). A new conversation (/clear, from
//! the window, by voice or typed): the chat gets its mark and the listener its confirmation.

use rand::seq::IndexedRandom;
use serde_json::{json, Value};

use super::injected;
use super::yes::is_yes;
use crate::chat;
use crate::config::{self, Config};
use crate::json::now;
use crate::paths::Paths;
use crate::state::{self, APPROVAL};
use crate::voice::busy::mark_turn;
use crate::voice::speak::say_reply;

/// Without the wake word: the speaker and a desk microphone could wake the listener.
fn notification_text(kind: &str, lang: &str) -> Option<&'static str> {
    match (kind, lang) {
        ("permission_prompt", "en") => Some("I'm waiting for your approval at the computer."),
        ("permission_prompt", _) => Some("Czekam na Twoją zgodę przy komputerze."),
        ("elicitation_dialog", "en") => Some("I asked a question with choices, answer at the computer."),
        ("elicitation_dialog", _) => Some("Zadałam pytanie z wyborem, odpowiedz przy komputerze."),
        _ => None,
    }
}

pub fn handle(paths: &Paths, data: &Value) {
    let config = config::load_or_default(paths);
    match data["hook_event_name"].as_str() {
        Some("UserPromptSubmit") => on_prompt(paths, &config, data["prompt"].as_str().unwrap_or("")),
        Some("SessionStart") if data["source"] == "clear" => {
            state::stamp(paths, state::CLEARED);
            state::set_work(paths, "idle", None);
            chat::mark_clear(paths);
        }
        Some("Notification") => {
            let kind = data["notification_type"].as_str().unwrap_or("");
            if let Some(text) = notification_text(kind, config.lang2()) {
                state::set_work(paths, "waiting", Some(kind));
                say_reply(paths, text);
            }
        }
        _ => {}
    }
}

fn on_prompt(paths: &Paths, config: &Config, prompt: &str) {
    state::set_work(paths, "busy", None);
    state::stamp(paths, crate::tokens::transcript::TURN); // the response time and its tokens
                                                          // a background command's end: Claude works on, but the user said nothing
    if injected::is_task_notification(prompt) {
        mark_turn(paths, false);
        for note in injected::notes(prompt, config.lang2()) {
            chat::append(paths, "note", &note);
        }
        return;
    }
    // the user's own words (not a scheduled command) may be answered aloud even while busy
    mark_turn(paths, !prompt.trim_start().starts_with(crate::hooks::yes::SCHEDULED));
    chat::append(paths, "user", prompt);
    // the gate: an approval only from the user's prompt, only for this turn
    let yes = is_yes(prompt, &config.strs("wake.end"));
    state::write(paths, APPROVAL, &json!({ "yes": yes, "at": now() }));
    let phrases = config.strs("voice.ack_phrases");
    if let Some(phrase) = phrases.choose(&mut rand::rng()) {
        say_reply(paths, phrase);
    }
}
