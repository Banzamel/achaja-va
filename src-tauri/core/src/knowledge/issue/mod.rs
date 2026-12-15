//! The knowledge base of my Jira issues: one dossier per issue with everything known about it, so a
//! question about an issue is answered at once, with the whole context. The news loop fills them
//! (news/dossier); the voice session reads them with `achaja knowledge issue <key or words>`.

pub mod find;
pub mod model;
pub mod report;
pub mod store;

use crate::error::{AppError, Result};
use crate::paths::Paths;

pub fn show(paths: &Paths, question: &str, everything: bool) {
    let dossiers = store::all(paths);
    match find::find(&dossiers, question).as_slice() {
        [] => println!("Nie ma tego zadania w bazie wiedzy - szukaj w Jirze."),
        [one] => print!("{}", report::text(one, everything)),
        many => {
            println!("Pasuje kilka zadan - podaj klucz:");
            many.iter().for_each(|dossier| println!("{}", report::row(dossier)));
        }
    }
}

pub fn list(paths: &Paths, waiting_only: bool) {
    let dossiers = store::all(paths);
    let shown: Vec<_> = dossiers
        .iter()
        .filter(|dossier| !waiting_only || !dossier.waiting.is_empty())
        .collect();
    println!("Zadan: {}", shown.len());
    shown.iter().for_each(|dossier| println!("{}", report::row(dossier)));
}

/// Issues that match a question to the knowledge base, under the Confluence notes.
pub fn print_matching(paths: &Paths, question: &str) {
    let dossiers = store::all(paths);
    let hits = find::find(&dossiers, question);
    if hits.is_empty() {
        return;
    }
    println!("Zadania z Jiry (calosc: achaja knowledge issue <klucz>):");
    hits.iter().for_each(|dossier| println!("{}", report::row(dossier)));
}

pub fn note(paths: &Paths, key: &str, text: &str) -> Result<()> {
    let key = key.trim().to_uppercase();
    if !store::is_key(&key) {
        return Err(AppError::msg("Podaj klucz zadania, np. ABC-12."));
    }
    store::add_note(paths, &key, text)?;
    println!("Zapisano przy zadaniu {key}.");
    Ok(())
}
