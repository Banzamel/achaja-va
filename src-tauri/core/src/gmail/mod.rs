//! `achaja gmail ...`: what the Claude Gmail connector lacks for the `gmail` skill — leaving a
//! mailing list (one-click POST of RFC 8058 when the sender supports it; a mailto is handed back
//! for Claude to send after the user's yes; a web link is only named, never opened), the user's
//! keep/junk sender rules, the log of clean-ups and the filters proposed for Gmail (filters.rs,
//! proposals.rs). Exit 3: Claude or the user has to act.

pub mod filters;
pub mod proposals;
mod unsubscribe;

pub use unsubscribe::parse_header;

use clap::Subcommand;
use serde_json::{json, Value};

use crate::error::Result;
use crate::json::{read_json, write_json};
use crate::paths::Paths;

#[derive(Debug, Subcommand)]
pub enum GmailCmd {
    /// Wypisanie z listy mailingowej
    Unsubscribe {
        #[arg(long)]
        header: String,
        #[arg(long, default_value = "")]
        post: String,
        #[arg(long, default_value = "")]
        sender: String,
    },
    /// Zawsze zachowuj nadawce
    Keep {
        sender: String,
        #[arg(long, default_value = "")]
        note: String,
    },
    /// Zawsze do kosza
    Junk {
        sender: String,
        #[arg(long, default_value = "")]
        note: String,
    },
    /// Usun zasade
    Forget { sender: String },
    /// Zasady i historia wypisan
    Rules,
    /// Proponuje filtr Gmaila: etykieta dla poczty od nadawcy, z tematem albo slowami
    Propose {
        #[arg(long)]
        label: String,
        #[arg(long, default_value = "")]
        from: String,
        #[arg(long, default_value = "")]
        subject: String,
        #[arg(long, default_value = "")]
        words: String,
        /// Poczta omija skrzynke odbiorcza
        #[arg(long)]
        archive: bool,
        #[arg(long)]
        mark_read: bool,
        #[arg(long, default_value = "")]
        note: String,
    },
    /// Propozycje filtrow i tryb (pytaj / samodzielnie / wylaczone)
    Filters,
    /// Zatwierdza propozycje: numer albo all
    Approve { which: String },
    /// Usuwa propozycje: numer albo all
    Reject { which: String },
    /// Plik importu zatwierdzonych filtrow (dla Claude in Chrome)
    FiltersFile,
    /// Zatwierdzone filtry zostaly zaimportowane w Gmailu
    FiltersDone,
    /// Zapis wyniku przegladu
    Log {
        #[arg(long, default_value_t = 0)]
        trashed: u64,
        #[arg(long, default_value_t = 0)]
        spam: u64,
        #[arg(long, default_value_t = 0)]
        unsubscribed: u64,
        #[arg(long, default_value_t = 0)]
        kept: u64,
    },
}

/// How many clean-up runs are kept, and how many unsubscriptions `gmail rules` lists.
const KEPT_RUNS: usize = 200;
const LISTED_UNSUBSCRIPTIONS: usize = 20;

pub(crate) fn file(paths: &Paths, name: &str) -> std::path::PathBuf {
    paths.state().join("gmail").join(name)
}

/// "Shop <News@Shop.pl>" -> "news@shop.pl": the key of a sender in the rules and the log.
pub fn sender_key(sender: &str) -> String {
    let sender = sender.trim().to_lowercase();
    match (sender.find('<'), sender.find('>')) {
        (Some(open), Some(close)) if close > open => sender[open + 1..close].to_string(),
        _ => sender,
    }
}

/// Keep / junk a sender, or forget its rule ("forget"); a sender has at most one rule.
fn set_rule(paths: &Paths, kind: &str, sender: &str, note: String) -> Result<i32> {
    let rules_file = file(paths, "rules.json");
    let mut rules: Value = read_json(&rules_file, json!({"keep": {}, "junk": {}}));
    let key = sender_key(sender);
    for list in ["keep", "junk"] {
        if let Some(senders) = rules[list].as_object_mut() {
            senders.remove(&key);
        } else {
            rules[list] = json!({});
        }
    }
    if kind != "forget" {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        rules[kind][&key] = json!({"note": note, "at": today});
    }
    write_json(&rules_file, &rules)?;
    let done = match kind {
        "keep" => "Zachowuje",
        "junk" => "Do kosza",
        _ => "Usunieto zasade",
    };
    println!("{done}: {key}");
    Ok(0)
}

fn print_rules(paths: &Paths) -> Result<i32> {
    let rules: Value = read_json(&file(paths, "rules.json"), json!({}));
    for (kind, title) in [("keep", "ZAWSZE ZACHOWAJ"), ("junk", "ZAWSZE DO KOSZA")] {
        println!("{title}:");
        for (sender, info) in rules[kind].as_object().cloned().unwrap_or_default() {
            let note = info["note"]
                .as_str()
                .filter(|x| !x.is_empty())
                .map(|x| format!("  - {x}"))
                .unwrap_or_default();
            println!("  {sender}{note}");
        }
    }
    println!("WYPISANIA (ostatnie 20):");
    let unsubscribed = read_json::<Vec<Value>>(&file(paths, "unsubscribed.json"), Vec::new());
    for attempt in unsubscribed.iter().take(LISTED_UNSUBSCRIPTIONS) {
        println!(
            "  {}  {}  {}  {}",
            attempt["at"].as_str().unwrap_or(""),
            attempt["sender"].as_str().unwrap_or(""),
            attempt["how"].as_str().unwrap_or(""),
            if attempt["ok"] == json!(true) { "OK" } else { "czeka" }
        );
    }
    if let Some(last) = read_json::<Vec<Value>>(&file(paths, "runs.json"), Vec::new()).first() {
        println!("OSTATNI PRZEGLAD: {last}");
    }
    Ok(0)
}

fn log_run(paths: &Paths, trashed: u64, spam: u64, unsubscribed: u64, kept: u64) -> Result<i32> {
    let mut runs: Vec<Value> = read_json(&file(paths, "runs.json"), Vec::new());
    let at = chrono::Local::now().format("%Y-%m-%d %H:%M").to_string();
    runs.insert(
        0,
        json!({"at": at, "trashed": trashed, "spam": spam, "unsubscribed": unsubscribed, "kept": kept}),
    );
    runs.truncate(KEPT_RUNS);
    write_json(&file(paths, "runs.json"), &runs)?;
    println!("Zapisano.");
    Ok(0)
}

pub fn run(paths: &Paths, cmd: GmailCmd) -> Result<i32> {
    match cmd {
        GmailCmd::Unsubscribe { header, post, sender } => {
            crate::runtime::block_on(async { Ok(unsubscribe::unsubscribe(paths, &header, &post, &sender).await) })
        }
        GmailCmd::Keep { sender, note } => set_rule(paths, "keep", &sender, note),
        GmailCmd::Junk { sender, note } => set_rule(paths, "junk", &sender, note),
        GmailCmd::Forget { sender } => set_rule(paths, "forget", &sender, String::new()),
        GmailCmd::Rules => print_rules(paths),
        GmailCmd::Propose {
            label,
            from,
            subject,
            words,
            archive,
            mark_read,
            note,
        } => {
            let filter = filters::Filter {
                label: label.trim().to_string(),
                from: from.trim().to_string(),
                subject: subject.trim().to_string(),
                words: words.trim().to_string(),
                archive,
                mark_read,
                note: note.trim().to_string(),
                state: String::new(),
            };
            proposals::propose(paths, &crate::config::load(paths)?, filter)
        }
        GmailCmd::Filters => proposals::print(paths, &crate::config::load(paths)?),
        GmailCmd::Approve { which } => proposals::approve(paths, &which),
        GmailCmd::Reject { which } => proposals::remove(paths, &which),
        GmailCmd::FiltersFile => proposals::write_file(paths),
        GmailCmd::FiltersDone => proposals::done(paths),
        GmailCmd::Log {
            trashed,
            spam,
            unsubscribed,
            kept,
        } => log_run(paths, trashed, spam, unsubscribed, kept),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unsubscribe_header() {
        let (https, mailto) = parse_header("<https://x.com/u?a=1>, <mailto:u@x.com?subject=stop>");
        assert_eq!(https, ["https://x.com/u?a=1"]);
        assert_eq!(mailto, ["mailto:u@x.com?subject=stop"]);
        assert_eq!(sender_key("Shop <News@Shop.pl>"), "news@shop.pl");
    }
}
