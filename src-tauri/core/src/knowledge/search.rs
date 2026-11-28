//! Finding notes for a question without a model: words of the question (lower case, without
//! Polish diacritics, ignoring short and common ones) scored against the title, the keywords and
//! the summary. Good enough to decide "read the note first" before searching Confluence.

use super::store::Note;

const STOP: &[&str] = &[
    "jak",
    "jaka",
    "jaki",
    "jakie",
    "czy",
    "gdzie",
    "kiedy",
    "ktory",
    "ktora",
    "jest",
    "sie",
    "dla",
    "the",
    "and",
    "what",
    "how",
    "where",
    "mowi",
    "dokumentacja",
    "confluence",
    "nasz",
    "nasza",
    "nasze",
    "mamy",
];

pub fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect()
}

pub fn words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = fold(text)
        .split_whitespace()
        .filter(|w| w.chars().count() >= 3 && !STOP.contains(w))
        .map(str::to_string)
        .collect();
    out.dedup();
    out
}

/// A word matches another when one starts with the other (Polish endings: "wdrożenia" ~ "wdrożeń").
fn near(a: &str, b: &str) -> bool {
    let stem = |w: &str| w.chars().take(5).collect::<String>();
    a == b || (a.chars().count() >= 4 && b.chars().count() >= 4 && stem(a) == stem(b))
}

pub fn score(note: &Note, query: &[String]) -> u32 {
    let title = words(&note.title);
    let keys = words(&note.keywords.join(" "));
    let body = words(&note.summary);
    query
        .iter()
        .map(|q| {
            let hit = |list: &[String]| list.iter().any(|w| near(w, q));
            (if hit(&title) { 3 } else { 0 }) + (if hit(&keys) { 2 } else { 0 }) + (if hit(&body) { 1 } else { 0 })
        })
        .sum()
}

/// The best notes for a question, best first (at most `limit`, only those that match at all).
pub fn find<'a>(notes: &'a [Note], question: &str, limit: usize) -> Vec<(&'a Note, u32)> {
    let q = words(question);
    let mut hits: Vec<(&Note, u32)> = notes
        .iter()
        .map(|n| (n, score(n, &q)))
        .filter(|(_, s)| *s > 0)
        .collect();
    hits.sort_by(|a, b| b.1.cmp(&a.1));
    hits.truncate(limit);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(title: &str, keys: &[&str], summary: &str) -> Note {
        Note {
            id: title.len().to_string(),
            title: title.into(),
            keywords: keys.iter().map(|k| k.to_string()).collect(),
            summary: summary.into(),
            ..Note::default()
        }
    }

    #[test]
    fn best_match_first_with_polish_endings() {
        let notes = vec![
            note("Wdrożenia na produkcję", &["deploy"], "W piątki do 14:00."),
            note("Urlopy", &["wolne"], "Wniosek w systemie HR."),
        ];
        let hits = find(&notes, "jak u nas wygląda wdrożenie na produkcji?", 3);
        assert_eq!(hits[0].0.title, "Wdrożenia na produkcję");
        assert_eq!(hits.len(), 1);
        assert!(
            find(&notes, "gdzie jest dokumentacja", 3).is_empty(),
            "only common words"
        );
        assert_eq!(fold("Zażółć"), "zazolc");
    }
}
