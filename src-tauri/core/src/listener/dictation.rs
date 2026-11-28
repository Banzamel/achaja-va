//! The control words from config.json and the recognizer that listens while Claude records: it
//! hands back an utterance once Vosk finishes it, or sooner when the end word is said last and
//! nothing new is heard for a moment.

use serde_json::Value;

use super::control::Ctl;
use super::wake::ends_with;
use crate::config::Config;
use crate::json::now;
use crate::stt::vosk::Recognizer;

/// The wake, end, cancel and new-conversation phrases with their thresholds.
pub struct Words {
    pub wake: Vec<String>,
    pub ends: Vec<String>,
    pub cancel: Vec<String>,
    pub clear: Vec<String>,
    pub end_match: f64,
    pub end_stable: f64,
    pub wake_confidence: f64,
    pub isolated: bool,
    pub debug: bool,
}

impl Words {
    pub fn new(config: &Config) -> Words {
        Words {
            wake: config.strs("wake.phrases"),
            ends: config.strs("wake.end"),
            cancel: config.strs("wake.cancel"),
            clear: config.strs("wake.clear"),
            end_match: config.f64_or("wake.end_match", 0.7),
            end_stable: config.f64_or("wake.end_stable_seconds", 0.6),
            wake_confidence: config.f64_or("wake.wake_confidence", 0.8),
            isolated: config.bool_or("wake.wake_isolated", true),
            debug: config.bool_or("wake.debug", true),
        }
    }
}

pub fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

/// The full-vocabulary recognizer of a recording and the partial text it has shown.
pub struct Dictation {
    recognizer: Recognizer,
    partial: String,
    partial_since: f64,
}

impl Dictation {
    pub fn new(recognizer: Recognizer) -> Dictation {
        Dictation {
            recognizer,
            partial: String::new(),
            partial_since: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.recognizer.reset();
        self.partial.clear();
    }

    /// The utterance this audio block completes, if any.
    pub fn heard(&mut self, chunk: &[i16], words: &Words, ctl: &mut Ctl) -> Option<String> {
        let text = if self.recognizer.accept(chunk) {
            text_of(&json(&self.recognizer.result()), "text")
        } else {
            self.settled_partial(words, ctl)?
        };
        self.partial.clear();
        (!text.is_empty()).then_some(text)
    }

    /// The quick way: the end word last and nothing new for end_stable seconds.
    fn settled_partial(&mut self, words: &Words, ctl: &mut Ctl) -> Option<String> {
        let now = now();
        let partial = text_of(&json(&self.recognizer.partial()), "partial");
        if partial != self.partial {
            self.partial = partial.clone();
            self.partial_since = now;
            ctl.bridge.set_heard(&partial);
        }
        if !partial.is_empty() {
            ctl.last_speech = now;
        }
        let stable = now - self.partial_since >= words.end_stable;
        if partial.is_empty() || !stable || !ends_with(&partial, &words.ends, words.end_match) {
            return None;
        }
        self.recognizer.reset();
        Some(partial)
    }
}

fn text_of(result: &Value, key: &str) -> String {
    result[key].as_str().unwrap_or("").trim().to_string()
}
