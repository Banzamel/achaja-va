//! One note per Confluence page in data\knowledge\<id>.md: a short header (title, space, link,
//! the page's version, when it was saved and last confirmed) and the summary Achaja wrote after
//! reading it. Plain Markdown, so the user can open and correct the notes.

use std::path::PathBuf;

use crate::error::{AppError, Result};
use crate::json::{now, read_text, write_text};
use crate::paths::Paths;

/// Confluence page ids are short numbers; anything longer is not one.
const MAX_ID_LEN: usize = 80;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub space: String,
    pub url: String,
    pub version: String,
    pub saved_at: f64,
    pub checked_at: f64,
    pub keywords: Vec<String>,
    pub summary: String,
}

pub fn dir(paths: &Paths) -> PathBuf {
    paths.data.join("knowledge")
}

fn safe(id: &str) -> Result<String> {
    let clean: String = id
        .trim()
        .chars()
        .filter(|x| x.is_ascii_alphanumeric() || *x == '-' || *x == '_')
        .collect();
    if clean.is_empty() || clean.len() > MAX_ID_LEN {
        return Err(AppError::msg(
            "Podaj identyfikator strony (cyfry z adresu albo z wyniku wyszukiwania).",
        ));
    }
    Ok(clean)
}

fn file(paths: &Paths, id: &str) -> Result<PathBuf> {
    Ok(dir(paths).join(format!("{}.md", safe(id)?)))
}

pub fn render(note: &Note) -> String {
    format!(
        "---\nid: {}\ntitle: {}\nspace: {}\nurl: {}\nversion: {}\nsaved_at: {}\nchecked_at: {}\nkeywords: {}\n---\n\n{}\n",
        note.id, note.title, note.space, note.url, note.version, note.saved_at as i64, note.checked_at as i64, note.keywords.join(", "), note.summary.trim()
    )
}

pub fn parse(text: &str) -> Option<Note> {
    let rest = text.strip_prefix("---\n")?;
    let (head, body) = rest.split_once("\n---\n")?;
    let mut note = Note {
        summary: body.trim().to_string(),
        ..Note::default()
    };
    for line in head.lines() {
        let Some((key, value)) = line
            .split_once(": ")
            .or_else(|| line.strip_suffix(':').map(|key| (key, "")))
        else {
            continue;
        };
        let value = value.trim().to_string();
        match key {
            "id" => note.id = value,
            "title" => note.title = value,
            "space" => note.space = value,
            "url" => note.url = value,
            "version" => note.version = value,
            "saved_at" => note.saved_at = value.parse().unwrap_or(0.0),
            "checked_at" => note.checked_at = value.parse().unwrap_or(0.0),
            "keywords" => {
                note.keywords = value
                    .split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect()
            }
            _ => {}
        }
    }
    (!note.id.is_empty()).then_some(note)
}

pub fn load(paths: &Paths, id: &str) -> Option<Note> {
    parse(&read_text(&file(paths, id).ok()?)?.replace("\r\n", "\n"))
}

pub fn all(paths: &Paths) -> Vec<Note> {
    let Ok(entries) = std::fs::read_dir(dir(paths)) else {
        return Vec::new();
    };
    let mut out: Vec<Note> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|x| x == "md"))
        .filter_map(|entry| read_text(&entry.path()).and_then(|text| parse(&text.replace("\r\n", "\n"))))
        .collect();
    out.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    out
}

pub fn save(paths: &Paths, note: &Note) -> Result<()> {
    let mut note = note.clone();
    note.id = safe(&note.id)?;
    if note.title.trim().is_empty() || note.summary.trim().is_empty() {
        return Err(AppError::msg("Notatka potrzebuje tytulu i streszczenia."));
    }
    let at = now();
    note.saved_at = at;
    note.checked_at = at;
    write_text(&file(paths, &note.id)?, &render(&note))
}

/// The page is still at `version`: the note is confirmed; Some(false) when it changed.
pub fn confirm(paths: &Paths, id: &str, version: &str) -> Result<Option<bool>> {
    let Some(mut note) = load(paths, id) else {
        return Ok(None);
    };
    if note.version.trim() != version.trim() {
        return Ok(Some(false));
    }
    note.checked_at = now();
    write_text(&file(paths, id)?, &render(&note))?;
    Ok(Some(true))
}

pub fn remove(paths: &Paths, id: &str) -> Result<bool> {
    let path = file(paths, id)?;
    Ok(path.exists() && std::fs::remove_file(path).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_confirm_and_remove() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let note = Note {
            id: "12345".into(),
            title: "Wdrożenia na produkcję".into(),
            space: "DEV".into(),
            version: "7".into(),
            keywords: vec!["deploy".into(), "produkcja".into()],
            summary: "Wdrożenia w piątki do 14:00.\nZgoda leada.".into(),
            ..Note::default()
        };
        save(&paths, &note).unwrap();
        let back = load(&paths, "12345").unwrap();
        assert_eq!(
            (back.title.as_str(), back.version.as_str(), back.keywords.len()),
            ("Wdrożenia na produkcję", "7", 2)
        );
        assert!(back.summary.contains("Zgoda leada."));
        assert_eq!(confirm(&paths, "12345", "7").unwrap(), Some(true));
        assert_eq!(confirm(&paths, "12345", "8").unwrap(), Some(false));
        assert_eq!(confirm(&paths, "999", "1").unwrap(), None);
        assert!(
            save(
                &paths,
                &Note {
                    id: "../x".into(),
                    ..note.clone()
                }
            )
            .is_ok(),
            "the id is cleaned, not a path"
        );
        assert!(dir.path().join("knowledge").join("x.md").exists());
        assert!(remove(&paths, "12345").unwrap());
        assert_eq!(all(&paths).len(), 1);
    }
}
