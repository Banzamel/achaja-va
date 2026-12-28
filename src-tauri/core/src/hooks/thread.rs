//! Replies in a thread: the window types them into the session as "[WATEK <id>] <text>", so the
//! marker travels with the prompt also when Claude is busy and queues it. The hook takes it off
//! before anything reads the user's words, and the answer goes to the same thread.

use crate::paths::Paths;
use crate::state::{self, THREAD};

const OPEN: &str = "[WATEK ";

/// (the thread's id, the user's words); an empty id is the main conversation.
pub fn split(prompt: &str) -> (&str, &str) {
    let marked = prompt
        .trim_start()
        .strip_prefix(OPEN)
        .and_then(|rest| rest.split_once(']'));
    match marked {
        Some((id, text)) if !id.is_empty() && id.chars().all(|x| x.is_ascii_alphanumeric()) => (id, text.trim()),
        _ => ("", prompt),
    }
}

/// The thread the current turn answers in (empty: the main conversation).
pub fn current(paths: &Paths) -> String {
    state::read(paths, THREAD)["id"].as_str().unwrap_or("").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_marker_off() {
        assert_eq!(split("[WATEK a1b2] tak, wyślij"), ("a1b2", "tak, wyślij"));
        assert_eq!(split("tak"), ("", "tak"));
        assert_eq!(split("[WATEK ../x] tak"), ("", "[WATEK ../x] tak"));
        assert_eq!(split("[ZAPLANOWANE] raport"), ("", "[ZAPLANOWANE] raport"));
    }
}
