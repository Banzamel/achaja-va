//! One note per Confluence page in data\knowledge\<id>.md: a short header (title, space, link,
//! the page's version, when it was saved and last confirmed) and the summary Achaja wrote after
//! reading it. Plain Markdown, so the user can open and correct the notes.

use std::path::PathBuf;

use crate::error::{AppError, Result};
use crate::json::{now, read_text, write_text};
use crate::paths::Paths;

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
    let s: String = id
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if s.is_empty() || s.len() > 80 {
        return Err(AppError::msg(
            "Podaj identyfikator strony (cyfry z adresu albo z wyniku wyszukiwania).",
        ));
    }
    Ok(s)
}

fn file(paths: &Paths, id: &str) -> Result<PathBuf> {
    Ok(dir(paths).join(format!("{}.md", safe(id)?)))
}

pub fn render(n: &Note) -> String {
    format!(
        "---\nid: {}\ntitle: {}\nspace: {}\nurl: {}\nversion: {}\nsaved_at: {}\nchecked_at: {}\nkeywords: {}\n---\n\n{}\n",
        n.id, n.title, n.space, n.url, n.version, n.saved_at as i64, n.checked_at as i64, n.keywords.join(", "), n.summary.trim()
    )
}

pub fn parse(text: &str) -> Option<Note> {
    let rest = text.strip_prefix("---\n")?;
    let (head, body) = rest.split_once("\n---\n")?;
    let mut n = Note {
        summary: body.trim().to_string(),
        ..Note::default()
    };
    for line in head.lines() {
        let Some((k, v)) = line
            .split_once(": ")
            .or_else(|| line.strip_suffix(':').map(|k| (k, "")))
        else {
            continue;
        };
        let v = v.trim().to_string();
        match k {
            "id" => n.id = v,
            "title" => n.title = v,
            "space" => n.space = v,
            "url" => n.url = v,
            "version" => n.version = v,
            "saved_at" => n.saved_at = v.parse().unwrap_or(0.0),
            "checked_at" => n.checked_at = v.parse().unwrap_or(0.0),
            "keywords" => {
                n.keywords = v
                    .split(',')
                    .map(|k| k.trim().to_string())
                    .filter(|k| !k.is_empty())
                    .collect()
            }
            _ => {}
        }
    }
    (!n.id.is_empty()).then_some(n)
}

pub fn load(paths: &Paths, id: &str) -> Option<Note> {
    parse(&read_text(&file(paths, id).ok()?)?.replace("\r\n", "\n"))
}

pub fn all(paths: &Paths) -> Vec<Note> {
    let Ok(entries) = std::fs::read_dir(dir(paths)) else {
        return Vec::new();
    };
    let mut out: Vec<Note> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
        .filter_map(|e| read_text(&e.path()).and_then(|t| parse(&t.replace("\r\n", "\n"))))
        .collect();
    out.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    out
}

pub fn save(paths: &Paths, n: &Note) -> Result<()> {
    let mut n = n.clone();
    n.id = safe(&n.id)?;
    if n.title.trim().is_empty() || n.summary.trim().is_empty() {
        return Err(AppError::msg("Notatka potrzebuje tytulu i streszczenia."));
    }
    let t = now();
    n.saved_at = t;
    n.checked_at = t;
    write_text(&file(paths, &n.id)?, &render(&n))
}

/// The page is still at `version`: the note is confirmed; Some(false) when it changed.
pub fn confirm(paths: &Paths, id: &str, version: &str) -> Result<Option<bool>> {
    let Some(mut n) = load(paths, id) else { return Ok(None) };
    if n.version.trim() != version.trim() {
        return Ok(Some(false));
    }
    n.checked_at = now();
    write_text(&file(paths, id)?, &render(&n))?;
    Ok(Some(true))
}

pub fn remove(paths: &Paths, id: &str) -> Result<bool> {
    let f = file(paths, id)?;
    Ok(f.exists() && std::fs::remove_file(f).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_confirm_and_remove() {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths::at(dir.path(), dir.path());
        let n = Note {
            id: "12345".into(),
            title: "Wdrożenia na produkcję".into(),
            space: "DEV".into(),
            version: "7".into(),
            keywords: vec!["deploy".into(), "produkcja".into()],
            summary: "Wdrożenia w piątki do 14:00.\nZgoda leada.".into(),
            ..Note::default()
        };
        save(&p, &n).unwrap();
        let back = load(&p, "12345").unwrap();
        assert_eq!(
            (back.title.as_str(), back.version.as_str(), back.keywords.len()),
            ("Wdrożenia na produkcję", "7", 2)
        );
        assert!(back.summary.contains("Zgoda leada."));
        assert_eq!(confirm(&p, "12345", "7").unwrap(), Some(true));
        assert_eq!(confirm(&p, "12345", "8").unwrap(), Some(false));
        assert_eq!(confirm(&p, "999", "1").unwrap(), None);
        assert!(
            save(
                &p,
                &Note {
                    id: "../x".into(),
                    ..n.clone()
                }
            )
            .is_ok(),
            "the id is cleaned, not a path"
        );
        assert!(dir.path().join("knowledge").join("x.md").exists());
        assert!(remove(&p, "12345").unwrap());
        assert_eq!(all(&p).len(), 1);
    }
}
