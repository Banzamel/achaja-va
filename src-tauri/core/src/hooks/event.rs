//! UserPromptSubmit and Notification hooks (only in the Achaja session). A prompt: the state
//! becomes "busy", the gate's approval for this turn is written, and a short "I'm on it" is
//! spoken (a background task's notification only becomes busy and a note in the chat). A
//! notification that Claude waits at the computer: it is said aloud and the state becomes
//! "waiting" (the listener then does not say "still working"). A new conversation (/clear, from
//! the window, by voice or typed): the chat gets its mark and the listener its confirmation.
//! With the user's prompt Claude also gets what the window shows and it has not seen: the notices
//! since the last prompt, or the thread the prompt replies in (context.rs).

use rand::seq::IndexedRandom;
use serde_json::{json, Value};

use super::yes::is_yes;
use super::{context, injected, thread};
use crate::chat::{self, ChatLine};
use crate::config::{self, Config};
use crate::json::now;
use crate::paths::Paths;
use crate::state::{self, APPROVAL, THREAD};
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

/// The JSON to print, when Claude is to get something along with the prompt.
pub fn handle(paths: &Paths, data: &Value) -> Option<Value> {
    let config = config::load_or_default(paths);
    match data["hook_event_name"].as_str() {
        Some("UserPromptSubmit") => {
            let context = on_prompt(paths, &config, data["prompt"].as_str().unwrap_or(""))?;
            return Some(json!({
                "hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": context}
            }));
        }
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
    None
}

fn on_prompt(paths: &Paths, config: &Config, prompt: &str) -> Option<String> {
    state::clear(paths, THREAD); // a turn cut short left its thread behind
    state::set_work(paths, "busy", None);
    state::stamp(paths, crate::tokens::transcript::TURN); // the response time and its tokens
                                                          // a background command's end: Claude works on, but the user said nothing
    if injected::is_task_notification(prompt) {
        mark_turn(paths, false);
        for note in injected::notes(prompt, config.lang2()) {
            chat::append(paths, "note", &note);
        }
        return None;
    }
    // the marker of a thread is the window's, the rest are the user's own words
    let (thread, prompt) = thread::split(prompt);
    let context = context::of(paths, thread);
    if !thread.is_empty() {
        state::write(paths, THREAD, &json!({ "id": thread }));
    }
    // the user's own words (not a scheduled command) may be answered aloud even while busy
    mark_turn(paths, !prompt.trim_start().starts_with(crate::hooks::yes::SCHEDULED));
    if !prompt.trim().is_empty() {
        chat::add(paths, &ChatLine::new(chat::USER, prompt).in_thread(thread));
    }
    // the gate: an approval only from the user's prompt, only for this turn
    let yes = is_yes(prompt, &config.strs("wake.end"));
    state::write(paths, APPROVAL, &json!({ "yes": yes, "at": now() }));
    let phrases = config.strs("voice.ack_phrases");
    if let Some(phrase) = phrases.choose(&mut rand::rng()) {
        say_reply(paths, phrase);
    }
    context
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prompt(paths: &Paths, text: &str) -> Option<String> {
        on_prompt(paths, &Config::new(json!({})), text)
    }

    #[test]
    fn a_yes_in_a_thread_approves_and_stays_in_it() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let notice = crate::notice::line(&json!({"source": "bridge", "title": "Most: praca", "text": "Podać termin?"}));
        chat::add(&paths, &notice);
        let context = prompt(&paths, &format!("[WATEK {}] tak", notice.id)).unwrap();
        assert!(context.contains("Podać termin?"));
        assert_eq!(state::read(&paths, THREAD)["id"], json!(notice.id));
        assert_eq!(state::read(&paths, APPROVAL)["yes"], json!(true));
        let (lines, _) = chat::read_since(&paths, 0);
        assert_eq!((lines[1].text.as_str(), &lines[1].thread), ("tak", &notice.id));
        prompt(&paths, "która godzina");
        assert!(state::read(&paths, THREAD).is_null());
    }

    #[test]
    fn a_bare_yes_comes_with_what_it_answers() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        crate::notice::note(
            &paths,
            &json!({"source": "bridge", "title": "Most: praca", "text": "Podać termin?"}),
        );
        assert!(prompt(&paths, "tak").unwrap().contains("Podać termin?"));
        assert!(prompt(&paths, "dzięki").is_none(), "told once");
    }
}
