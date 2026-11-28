//! Is the user's prompt a "yes" to what Achaja asked? Only the user's own dictated prompt can
//! approve a gated action; a scheduled command ([ZAPLANOWANE]) never does.

use std::sync::OnceLock;

use regex::Regex;

use crate::text::fold;

pub const SCHEDULED: &str = "[ZAPLANOWANE]";

const YES: &[&str] = &[
    "tak",
    "yes",
    "potwierdzam",
    "zgoda",
    "zgadzam",
    "dawaj",
    "jasne",
    "oczywiscie",
    "ok",
    "okej",
    "okay",
    "dobrze",
    "rob",
    "zrob",
    "wyslij",
    "usun",
    "smialo",
    "sure",
    "confirm",
    "confirmed",
    "yep",
    "yeah",
    "go",
    "proceed",
    "send",
    "delete",
    "do",
    "wypchnij",
    "push",
    "otworz",
    "zamknij",
    "instaluj",
    "zainstaluj",
];
/// A longer prompt is a new command, not an answer.
const MAX_WORDS: usize = 12;
const NO: &[&str] = &[
    "nie", "no", "not", "dont", "stop", "anuluj", "cancel", "czekaj", "wait", "nigdy", "never",
];

/// The folded prompt without the end word that closed it (the longest end words tried first).
fn without_end_word(folded_prompt: &str, ends: &[String]) -> String {
    let mut text = folded_prompt.to_string();
    let mut folded: Vec<String> = ends.iter().map(|end| fold(end)).collect();
    folded.sort_by_key(|end| std::cmp::Reverse(end.len()));
    for end in folded.iter().filter(|end| !end.is_empty()) {
        if let Ok(pattern) = Regex::new(&format!(r"\b{}\W*$", regex::escape(end))) {
            text = pattern.replace(text.trim(), "").into_owned();
        }
    }
    text
}

/// `ends`: the end words ("wykonaj") that may close a dictated prompt.
pub fn is_yes(prompt: &str, ends: &[String]) -> bool {
    static WORDS: OnceLock<Option<Regex>> = OnceLock::new();
    if prompt.trim().is_empty() || prompt.trim_start().starts_with(SCHEDULED) {
        return false;
    }
    let text = without_end_word(&fold(prompt), ends);
    let Some(pattern) = WORDS.get_or_init(|| Regex::new("[a-z]+").ok()).as_ref() else {
        return false;
    };
    let cleaned = text.replace('\'', "");
    let mut words: Vec<&str> = pattern.find_iter(&cleaned).map(|found| found.as_str()).collect();
    // Polish "no tak", "no dobrze"
    let polish_well = words.len() > 1
        && ["no", "noo"].contains(&words[0])
        && ["tak", "dobrze", "jasne", "dawaj", "okej", "ok"].contains(&words[1]);
    if polish_well {
        words.remove(0);
    }
    if words.is_empty() || words.len() > MAX_WORDS || words.iter().any(|word| NO.contains(word)) {
        return false;
    }
    YES.contains(&words[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ends() -> Vec<String> {
        vec!["wykonaj".into(), "execute".into()]
    }

    #[test]
    fn recognizes_yes_and_no() {
        assert!(is_yes("Tak, wyślij wykonaj", &ends()));
        assert!(is_yes("no tak", &ends()));
        assert!(is_yes("Yes please execute.", &ends()));
        assert!(!is_yes("nie, nie wysyłaj", &ends()));
        assert!(!is_yes("tak ale nie teraz", &ends()));
        assert!(!is_yes("[ZAPLANOWANE] tak", &ends()));
        assert!(!is_yes("co nowego w poczcie", &ends()));
    }
}
