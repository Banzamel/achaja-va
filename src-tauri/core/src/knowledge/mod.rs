//! Achaja's own notes about the company's knowledge base, so the same question is not looked up
//! in Confluence twice: after reading a page the voice session saves a summary with the page's
//! version (`achaja knowledge save`), and the next question starts with `achaja knowledge find`.
//! A note is used as it is when the page still has that version (a cheap check of the version,
//! without reading the page) and is re-read only when the page changed or the note is older
//! than knowledge.max_age_days. What is known about each Jira issue is in `issue`.

pub mod issue;
pub mod search;
pub mod store;

use clap::Subcommand;

use crate::error::{AppError, Result};
use crate::json::{now, read_text};
use crate::paths::Paths;
use store::Note;

const DAY_SECS: f64 = 86_400.0;
/// `find` prints the best few notes; more would only lengthen what the session reads.
const MAX_HITS: usize = 3;

#[derive(Debug, Subcommand)]
pub enum KnowledgeCmd {
    /// Notatki pasujace do pytania (najlepsze najpierw)
    Find {
        query: Vec<String>,
    },
    /// Zapisz streszczenie przeczytanej strony
    Save {
        #[arg(long)]
        id: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        version: String,
        #[arg(long, default_value = "")]
        space: String,
        #[arg(long, default_value = "")]
        url: String,
        /// Slowa kluczowe po przecinku
        #[arg(long, default_value = "")]
        keywords: String,
        #[arg(long)]
        summary: Option<String>,
        /// Streszczenie z pliku (dluzsze teksty)
        #[arg(long)]
        summary_file: Option<String>,
    },
    /// Strona ma nadal te wersje: notatka aktualna
    Confirm {
        id: String,
        version: String,
    },
    /// Pelna notatka
    Show {
        id: String,
    },
    List,
    Remove {
        id: String,
    },
    /// Wszystko o zadaniu z Jiry: streszczenie, komentarze, pliki, Slack (klucz albo slowa z tytulu)
    Issue {
        question: Vec<String>,
        /// Wszystkie komentarze i wiadomosci, nie tylko ostatnie
        #[arg(long)]
        all: bool,
    },
    /// Zadania z Jiry w bazie wiedzy
    Issues {
        /// Tylko te, w ktorych ktos czeka na mnie
        #[arg(long)]
        waiting: bool,
    },
    /// Dopisz ustalenie do zadania z Jiry (tylko w bazie wiedzy, nie w Jirze)
    IssueNote {
        key: String,
        text: Vec<String>,
    },
}

fn age_days(note: &Note) -> f64 {
    (now() - note.checked_at) / DAY_SECS
}

fn max_age(paths: &Paths) -> f64 {
    crate::config::load_or_default(paths).f64_or("knowledge.max_age_days", 30.0)
}

fn line(note: &Note, stale_after: f64) -> String {
    let fresh = if age_days(note) > stale_after {
        "SPRAWDZ WERSJE (stara notatka)"
    } else {
        "aktualna"
    };
    format!(
        "[{}] {} | przestrzen {} | wersja {} | {} | {:.0} dni",
        note.id,
        note.title,
        if note.space.is_empty() { "?" } else { &note.space },
        note.version,
        fresh,
        age_days(note)
    )
}

pub fn cli(paths: &Paths, command: KnowledgeCmd) -> Result<i32> {
    let stale_after = max_age(paths);
    match command {
        KnowledgeCmd::Find { query } => {
            let notes = store::all(paths);
            let hits = search::find(&notes, &query.join(" "), MAX_HITS);
            if hits.is_empty() {
                println!("Brak notatek - szukaj w Confluence, a po przeczytaniu strony zapisz streszczenie (achaja knowledge save).");
            }
            for (note, score) in hits {
                println!("{} | trafnosc {score}\n{}\n", line(note, stale_after), note.summary);
            }
            issue::print_matching(paths, &query.join(" "));
        }
        KnowledgeCmd::Save {
            id,
            title,
            version,
            space,
            url,
            keywords,
            summary,
            summary_file,
        } => {
            let summary = match (summary, summary_file) {
                (Some(text), _) => text,
                (None, Some(file)) => read_text(std::path::Path::new(&file))
                    .ok_or_else(|| AppError::msg(format!("Nie moge przeczytac {file}.")))?,
                (None, None) => return Err(AppError::msg("Podaj --summary albo --summary-file.")),
            };
            let keywords = keywords
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            store::save(
                paths,
                &Note {
                    id,
                    title,
                    space,
                    url,
                    version,
                    keywords,
                    summary,
                    ..Note::default()
                },
            )?;
            println!("Zapisano notatke.");
        }
        KnowledgeCmd::Confirm { id, version } => match store::confirm(paths, &id, &version)? {
            Some(true) => println!("Notatka aktualna - odpowiadaj z niej."),
            Some(false) => println!("Strona sie zmienila - przeczytaj ja ponownie i zapisz nowa notatke."),
            None => println!("Nie ma notatki {id}."),
        },
        KnowledgeCmd::Show { id } => match store::load(paths, &id) {
            Some(n) => println!("{}\n{}\n\n{}", line(&n, stale_after), n.url, n.summary),
            None => println!("Nie ma notatki {id}."),
        },
        KnowledgeCmd::List => {
            let notes = store::all(paths);
            println!("Notatek: {}", notes.len());
            for note in &notes {
                println!("{}", line(note, stale_after));
            }
        }
        KnowledgeCmd::Issue { question, all } => issue::show(paths, &question.join(" "), all),
        KnowledgeCmd::Issues { waiting } => issue::list(paths, waiting),
        KnowledgeCmd::IssueNote { key, text } => issue::note(paths, &key, &text.join(" "))?,
        KnowledgeCmd::Remove { id } => println!(
            "{}",
            if store::remove(paths, &id)? {
                "Usunieto."
            } else {
                "Nie ma takiej notatki."
            }
        ),
    }
    Ok(0)
}
