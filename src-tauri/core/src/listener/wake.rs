//! Recognizing the control words in Vosk's results: the wake word (its own utterance, every
//! word confident enough) and the end word (fuzzy: the small model hears "wykonaj" as
//! "wykonanie", "wygodniej"...).

use std::collections::HashSet;

use serde_json::Value;

use crate::text::ratio;

/// The wake phrase in a finished utterance, its words at least `min_conf` sure. Variants of one
/// phrase ("aha ja", "a ha ja", "acha ja") share the confidence of the words they differ in, so
/// for those words the threshold is divided by the number of variants; words common to all of
/// them ("ja") need the full threshold. `isolated`: the utterance is the phrase alone.
pub fn wake_heard(result: &Value, phrases: &[String], min_conf: f64, isolated: bool) -> bool {
    let text = result["text"].as_str().unwrap_or("");
    let words = result["result"].as_array().cloned().unwrap_or_default();
    let sets: Vec<HashSet<&str>> = phrases
        .iter()
        .map(|phrase| phrase.split_whitespace().collect())
        .collect();
    let common: HashSet<&str> = match sets.split_first() {
        Some((first, rest)) => first
            .iter()
            .filter(|word| rest.iter().all(|set| set.contains(*word)))
            .copied()
            .collect(),
        None => HashSet::new(),
    };
    let sure_enough = |heard: &Value| {
        let word = heard["word"].as_str().unwrap_or("");
        let need = if common.contains(word) {
            min_conf
        } else {
            min_conf / phrases.len() as f64
        };
        heard["conf"].as_f64().unwrap_or(0.0) >= need
    };
    phrases.iter().any(|phrase| {
        let present = if isolated {
            text == phrase
        } else {
            format!(" {text} ").contains(&format!(" {phrase} "))
        };
        if !present {
            return false;
        }
        let parts: Vec<&str> = phrase.split_whitespace().collect();
        let checks: Vec<bool> = words
            .iter()
            .filter(|heard| parts.contains(&heard["word"].as_str().unwrap_or("")))
            .map(&sure_enough)
            .collect();
        !checks.is_empty() && checks.iter().all(|x| *x)
    })
}

pub fn is_end_word(word: &str, ends: &[String], threshold: f64) -> bool {
    ends.iter().any(|end| {
        let similarity = ratio(word, end);
        // the same first letters let a slightly worse match pass
        let same_start = word.chars().take(2).eq(end.chars().take(2));
        similarity >= threshold || (same_start && similarity >= threshold - 0.1)
    })
}

pub fn ends_with(text: &str, ends: &[String], threshold: f64) -> bool {
    text.split_whitespace()
        .last()
        .is_some_and(|word| is_end_word(word, ends, threshold))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn phrases() -> Vec<String> {
        vec!["aha ja".into(), "acha ja".into(), "a ha ja".into()]
    }

    #[test]
    fn wake_word_needs_confidence_and_isolation() {
        let sure = json!({"text": "aha ja", "result": [{"word": "aha", "conf": 0.4}, {"word": "ja", "conf": 0.9}]});
        assert!(wake_heard(&sure, &phrases(), 0.8, true));
        let weak = json!({"text": "aha ja", "result": [{"word": "aha", "conf": 0.4}, {"word": "ja", "conf": 0.5}]});
        assert!(!wake_heard(&weak, &phrases(), 0.8, true));
        let crowd =
            json!({"text": "[unk] aha ja", "result": [{"word": "aha", "conf": 1.0}, {"word": "ja", "conf": 1.0}]});
        assert!(!wake_heard(&crowd, &phrases(), 0.8, true));
        assert!(wake_heard(&crowd, &phrases(), 0.8, false));
    }

    #[test]
    fn end_word_is_fuzzy() {
        let ends = vec!["wykonaj".to_string()];
        assert!(ends_with("otwórz kalkulator wykonaj", &ends, 0.7));
        assert!(ends_with("otwórz kalkulator wykonanie", &ends, 0.7));
        assert!(!ends_with("otwórz kalkulator", &ends, 0.7));
    }
}
