//! Finding an issue from what was said: its key in any spelling ("abc 12", "ABC-12"), its number
//! alone when only one issue has it, or words of its title and summary.

use super::model::Dossier;
use crate::knowledge::search;
use crate::knowledge::store::Note;

const MAX_HITS: usize = 3;

fn plain(text: &str) -> String {
    text.chars()
        .filter(|x| x.is_ascii_alphanumeric())
        .map(|x| x.to_ascii_uppercase())
        .collect()
}

fn as_note(dossier: &Dossier) -> Note {
    Note {
        id: dossier.key.clone(),
        title: dossier.title.clone(),
        keywords: vec![dossier.key.clone()],
        summary: format!("{} {}", dossier.summary, dossier.description),
        ..Note::default()
    }
}

fn by_key<'a>(dossiers: &'a [Dossier], wanted: &str) -> Option<&'a Dossier> {
    if let Some(exact) = dossiers.iter().find(|dossier| plain(&dossier.key) == wanted) {
        return Some(exact);
    }
    let number = !wanted.is_empty() && wanted.chars().all(|x| x.is_ascii_digit());
    let mut same = dossiers
        .iter()
        .filter(|dossier| number && dossier.key.rsplit('-').next() == Some(wanted));
    same.next().filter(|_| same.next().is_none())
}

/// The issues the question is about, best first: one when it names a key.
pub fn find<'a>(dossiers: &'a [Dossier], question: &str) -> Vec<&'a Dossier> {
    if let Some(found) = by_key(dossiers, &plain(question)) {
        return vec![found];
    }
    let named: Vec<&Dossier> = dossiers
        .iter()
        .filter(|dossier| names_key(question, &dossier.key))
        .collect();
    if !named.is_empty() {
        return named;
    }
    let notes: Vec<Note> = dossiers.iter().map(as_note).collect();
    search::find(&notes, question, MAX_HITS)
        .into_iter()
        .filter_map(|(note, _)| dossiers.iter().find(|dossier| dossier.key == note.id))
        .collect()
}

/// True when the text names this key ("ABC-1" is not in "ABC-12" or "XABC-1").
pub fn names_key(text: &str, key: &str) -> bool {
    let (text, key) = (text.to_ascii_uppercase(), key.to_ascii_uppercase());
    let part_of_word = |x: Option<char>| x.is_some_and(char::is_alphanumeric);
    !key.is_empty()
        && text.match_indices(&key).any(|(at, _)| {
            !part_of_word(text[..at].chars().next_back()) && !part_of_word(text[at + key.len()..].chars().next())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier(key: &str, title: &str) -> Dossier {
        Dossier {
            key: key.into(),
            title: title.into(),
            ..Dossier::default()
        }
    }

    #[test]
    fn finds_by_key_number_and_words() {
        let all = [
            dossier("ABC-12", "Logowanie przez Google"),
            dossier("ABC-1", "Eksport faktur"),
            dossier("XYZ-1", "Migracja bazy"),
        ];
        let keys =
            |question: &str| -> Vec<&str> { find(&all, question).iter().map(|found| found.key.as_str()).collect() };
        assert_eq!(keys("abc 12"), ["ABC-12"]);
        assert_eq!(keys("12"), ["ABC-12"]);
        assert!(keys("1").is_empty(), "two issues have this number");
        assert_eq!(keys("co słychać w abc-1?"), ["ABC-1"]);
        assert_eq!(keys("jak idzie migracja"), ["XYZ-1"]);
    }

    #[test]
    fn a_key_is_a_whole_word() {
        assert!(names_key("zobacz https://x.atlassian.net/browse/ABC-1?x", "ABC-1"));
        assert!(names_key("Żółw (abc-1)", "ABC-1"));
        assert!(!names_key("ABC-12 i XABC-1", "ABC-1"));
    }
}
