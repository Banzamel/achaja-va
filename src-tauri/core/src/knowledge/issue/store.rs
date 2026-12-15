//! One file per Jira issue, data\knowledge\jira\<KEY>.json, next to the notes about Confluence
//! pages. An issue that left the board keeps its file: what was known about it may be asked later.

use std::path::PathBuf;

use super::model::{Dossier, Message, OwnNote};
use crate::error::{AppError, Result};
use crate::json::{now, read_json, write_json};
use crate::paths::Paths;

const MESSAGES_MAX: usize = 60;
const NOTES_MAX: usize = 40;
const NOTE_CHARS: usize = 2000;
const KEY_CHARS: usize = 30;

fn dir(paths: &Paths) -> PathBuf {
    crate::knowledge::store::dir(paths).join("jira")
}

/// "ABC-12": letters and digits, a dash, a number. Anything else never becomes a file name.
pub fn is_key(key: &str) -> bool {
    let Some((project, number)) = key.split_once('-') else {
        return false;
    };
    key.len() <= KEY_CHARS
        && project.starts_with(|x: char| x.is_ascii_alphabetic())
        && project.chars().all(|x| x.is_ascii_alphanumeric() || x == '_')
        && !number.is_empty()
        && number.chars().all(|x| x.is_ascii_digit())
}

fn file(paths: &Paths, key: &str) -> Option<PathBuf> {
    is_key(key).then(|| dir(paths).join(format!("{key}.json")))
}

pub fn load(paths: &Paths, key: &str) -> Option<Dossier> {
    let dossier: Dossier = read_json(&file(paths, key)?, Dossier::default());
    (!dossier.key.is_empty()).then_some(dossier)
}

pub fn all(paths: &Paths) -> Vec<Dossier> {
    let Ok(entries) = std::fs::read_dir(dir(paths)) else {
        return Vec::new();
    };
    let mut out: Vec<Dossier> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            load(paths, name.strip_suffix(".json")?)
        })
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

pub fn save(paths: &Paths, dossier: &Dossier) -> Result<()> {
    let file = file(paths, &dossier.key).ok_or_else(|| AppError::msg("To nie jest klucz zadania Jiry."))?;
    write_json(&file, dossier)
}

/// Adds the messages that are not there yet and returns them; the newest MESSAGES_MAX stay.
pub fn add_messages(dossier: &mut Dossier, found: Vec<Message>) -> Vec<Message> {
    let mut added = Vec::new();
    for message in found {
        let known = dossier.messages.iter().any(|old| old.id == message.id);
        if !known && !message.id.is_empty() && !message.text.trim().is_empty() {
            dossier.messages.push(message.clone());
            added.push(message);
        }
    }
    dossier.messages.sort_by(|a, b| a.at.total_cmp(&b.at));
    let extra = dossier.messages.len().saturating_sub(MESSAGES_MAX);
    dossier.messages.drain(..extra);
    added
}

/// The user's own note: something agreed aloud that neither Jira nor Slack knows.
pub fn add_note(paths: &Paths, key: &str, text: &str) -> Result<()> {
    let text = crate::text::truncate_chars(text.trim(), NOTE_CHARS);
    if text.is_empty() {
        return Err(AppError::msg("Podaj tresc notatki."));
    }
    let mut dossier = load(paths, key).unwrap_or_else(|| Dossier {
        key: key.to_string(),
        ..Dossier::default()
    });
    dossier.notes.push(OwnNote { at: now(), text });
    let extra = dossier.notes.len().saturating_sub(NOTES_MAX);
    dossier.notes.drain(..extra);
    dossier.stale = true;
    save(paths, &dossier)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, at: f64) -> Message {
        Message {
            id: id.into(),
            at,
            text: "Tekst".into(),
            ..Message::default()
        }
    }

    #[test]
    fn only_real_keys_become_files() {
        for key in ["ABC-12", "A1_B-7"] {
            assert!(is_key(key), "{key}");
        }
        for key in ["", "ABC", "ABC-", "-12", "../x-1", "ABC-1/2", "ABC 12", "1-2"] {
            assert!(!is_key(key), "{key}");
        }
    }

    #[test]
    fn keeps_notes_and_each_message_once() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        add_note(&paths, "ABC-12", " Klient woli wariant B. ").unwrap();
        assert!(add_note(&paths, "../x", "Tekst").is_err());
        let mut dossier = load(&paths, "ABC-12").unwrap();
        assert!(dossier.stale && dossier.notes[0].text == "Klient woli wariant B.");

        assert_eq!(
            add_messages(&mut dossier, vec![message("C:2", 2.0), message("C:1", 1.0)]).len(),
            2
        );
        assert!(add_messages(&mut dossier, vec![message("C:1", 1.0), message("", 3.0)]).is_empty());
        assert_eq!(dossier.messages[0].id, "C:1", "oldest first");
        save(&paths, &dossier).unwrap();
        assert_eq!(all(&paths), [dossier]);
        assert!(crate::knowledge::store::all(&paths).is_empty(), "not a Confluence note");
    }
}
