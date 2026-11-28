//! Finding notes for a question without a model: words of the question (lower case, without
//! Polish diacritics, ignoring short and common ones) scored against the title, the keywords and
//! the summary. Good enough to decide "read the note first" before searching Confluence.

use super::store::Note;

/// Shorter words say too little to match on.
const MIN_WORD: usize = 3;
/// Words this long or longer match by their first STEM letters (Polish endings differ).
const MIN_STEMMED: usize = 4;
const STEM: usize = 5;
/// A hit in the title counts most, then in the keywords, then in the summary.
const TITLE_WEIGHT: u32 = 3;
const KEYWORD_WEIGHT: u32 = 2;
const SUMMARY_WEIGHT: u32 = 1;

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
        .map(|letter| match letter {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            other if other.is_alphanumeric() => other,
            _ => ' ',
        })
        .collect()
}

pub fn words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = fold(text)
        .split_whitespace()
        .filter(|word| word.chars().count() >= MIN_WORD && !STOP.contains(word))
        .map(str::to_string)
        .collect();
    out.dedup();
    out
}

/// A word matches another when one starts with the other (Polish endings: "wdrożenia" ~ "wdrożeń").
fn near(word: &str, other: &str) -> bool {
    let stem = |text: &str| text.chars().take(STEM).collect::<String>();
    word == other
        || (word.chars().count() >= MIN_STEMMED && other.chars().count() >= MIN_STEMMED && stem(word) == stem(other))
}

pub fn score(note: &Note, query: &[String]) -> u32 {
    let title = words(&note.title);
    let keys = words(&note.keywords.join(" "));
    let body = words(&note.summary);
    query
        .iter()
        .map(|wanted| {
            let hit = |list: &[String]| list.iter().any(|word| near(word, wanted));
            let points = |found: bool, weight: u32| if found { weight } else { 0 };
            points(hit(&title), TITLE_WEIGHT) + points(hit(&keys), KEYWORD_WEIGHT) + points(hit(&body), SUMMARY_WEIGHT)
        })
        .sum()
}

/// The best notes for a question, best first (at most `limit`, only those that match at all).
pub fn find<'a>(notes: &'a [Note], question: &str, limit: usize) -> Vec<(&'a Note, u32)> {
    let wanted = words(question);
    let mut hits: Vec<(&Note, u32)> = notes
        .iter()
        .map(|note| (note, score(note, &wanted)))
        .filter(|(_, score)| *score > 0)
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
            keywords: keys.iter().map(|x| x.to_string()).collect(),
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
