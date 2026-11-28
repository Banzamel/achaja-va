//! The spoken mail report: important mail with sender and gist, the rest as numbers ("I removed
//! 30 ads and 2 spam messages"), in Polish with the right plural forms, or in English.

use super::log::Entry;
use super::neutral::{neutral, no_wake, speak_name};
use crate::text::cap;

pub fn label(category: &str, lang: &str) -> String {
    let pl = [
        ("important", "ważne"),
        ("normal", "zwykłe"),
        ("ad", "reklama"),
        ("spam", "spam"),
        ("threat", "zagrożenie"),
    ];
    if lang == "pl" {
        pl.iter()
            .find(|(key, _)| *key == category)
            .map(|(_, polish)| polish.to_string())
            .unwrap_or_else(|| category.to_string())
    } else {
        category.to_string()
    }
}

fn forms(category: &str, lang: &str) -> (&'static str, &'static str, &'static str) {
    match (lang, category) {
        ("pl", "important") => ("jeden ważny mail", "ważne maile", "ważnych maili"),
        ("pl", "normal") => ("jeden zwykły mail", "zwykłe maile", "zwykłych maili"),
        ("pl", "ad") => ("jedną reklamę", "reklamy", "reklam"),
        ("pl", "spam") => ("jeden spam", "spamy", "spamów"),
        ("pl", _) => (
            "jedną podejrzaną wiadomość",
            "podejrzane wiadomości",
            "podejrzanych wiadomości",
        ),
        (_, "important") => ("one important e-mail", "important e-mails", "important e-mails"),
        (_, "normal") => ("one ordinary e-mail", "ordinary e-mails", "ordinary e-mails"),
        (_, "ad") => ("one ad", "ads", "ads"),
        (_, "spam") => ("one spam message", "spam messages", "spam messages"),
        _ => ("one suspicious e-mail", "suspicious e-mails", "suspicious e-mails"),
    }
}

pub fn count_phrase(count: usize, category: &str, lang: &str) -> String {
    let (one, few, many) = forms(category, lang);
    if count == 1 {
        return one.to_string();
    }
    // Polish: 2-4, 22-24, ... take the "few" form, but 12-14 the "many" one
    let polish_few = (2..=4).contains(&(count % 10)) && !(12..=14).contains(&(count % 100));
    if lang == "pl" && polish_few {
        return format!("{count} {few}");
    }
    format!("{count} {many}")
}

fn join_words(items: &[String], lang: &str) -> String {
    match items.len() {
        0 => String::new(),
        1 => items[0].clone(),
        n => format!(
            "{}{}{}",
            items[..n - 1].join(", "),
            if lang == "pl" { " i " } else { " and " },
            items[n - 1]
        ),
    }
}

pub struct ReportOptions<'a> {
    pub lang: &'a str,
    pub intro: &'a str,
    pub names: usize,
    pub multi_account: bool,
    pub wake_phrases: &'a [String],
}

/// "from <sender>[ in <account>]: <gist>", safe to speak (no wake word, nothing hidden).
fn source(entry: &Entry, options: &ReportOptions) -> String {
    let pl = options.lang == "pl";
    let place = match (options.multi_account, pl) {
        (false, _) => String::new(),
        (true, true) => format!(" na koncie {}", entry.account),
        (true, false) => format!(" in {}", entry.account),
    };
    let gist = if entry.summary.is_empty() {
        &entry.subject
    } else {
        &entry.summary
    };
    let about = no_wake(&neutral(gist, true), options.wake_phrases)
        .trim_end_matches('.')
        .to_string();
    let who = speak_name(&entry.from_name, &entry.from_addr);
    let who = Some(no_wake(&who, options.wake_phrases))
        .filter(|x| !x.is_empty())
        .unwrap_or(who);
    format!("{} {who}{place}: {about}", if pl { "od" } else { "from" })
}

/// One important mail is told in full; more are counted and the first `names` told.
fn important_parts(mut important: Vec<&Entry>, options: &ReportOptions) -> Vec<String> {
    let pl = options.lang == "pl";
    important.sort_by_key(|e| !e.unread); // unread first
    if important.is_empty() {
        return Vec::new();
    }
    if important.len() == 1 {
        let intro = if pl { "Ważny mail " } else { "Important e-mail " };
        return vec![format!("{intro}{}.", source(important[0], options))];
    }
    let mut parts = vec![format!(
        "{}.",
        cap(&count_phrase(important.len(), "important", options.lang))
    )];
    parts.extend(
        important
            .iter()
            .take(options.names)
            .map(|entry| format!("{}.", cap(&source(entry, options)))),
    );
    if important.len() > options.names {
        let more = important.len() - options.names;
        parts.push(if pl {
            format!("I jeszcze {more}.")
        } else {
            format!("And {more} more.")
        });
    }
    parts
}

pub fn report(entries: &[Entry], options: &ReportOptions) -> String {
    let pl = options.lang == "pl";
    let lang = options.lang;
    let of_category = |category: &str| entries.iter().filter(|e| e.category == category).collect::<Vec<_>>();
    let mut parts: Vec<String> = if options.intro.is_empty() {
        Vec::new()
    } else {
        vec![options.intro.to_string()]
    };

    parts.extend(important_parts(of_category("important"), options));

    let removed: Vec<String> = ["ad", "spam"]
        .iter()
        .map(|category| (category, of_category(category).len()))
        .filter(|(_, count)| *count > 0)
        .map(|(category, count)| count_phrase(count, category, lang))
        .collect();
    if !removed.is_empty() {
        let intro = if pl {
            "Usunęłam ze skrzynki "
        } else {
            "I removed from the inbox "
        };
        parts.push(format!("{intro}{}.", join_words(&removed, lang)));
    }

    let threats = of_category("threat");
    if !threats.is_empty() {
        let detail = if threats.len() == 1 {
            format!(", {}", source(threats[0], options))
        } else {
            String::new()
        };
        let intro = if pl { "Odizolowałam " } else { "I quarantined " };
        parts.push(format!(
            "{intro}{}{detail}.",
            count_phrase(threats.len(), "threat", lang)
        ));
    }

    let normal = of_category("normal");
    if !normal.is_empty() {
        let kept = if pl {
            " zostawiłam w skrzynce."
        } else {
            " left in the inbox."
        };
        parts.push(format!("{}{kept}", cap(&count_phrase(normal.len(), "normal", lang))));
    }

    let nothing_said = parts.len() == usize::from(!options.intro.is_empty());
    if nothing_said {
        parts.push(if pl {
            "Nic nowego w poczcie.".into()
        } else {
            "Nothing new in the mail.".into()
        });
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(category: &str, name: &str, summary: &str) -> Entry {
        Entry {
            category: category.into(),
            from_name: name.into(),
            summary: summary.into(),
            unread: true,
            ..Default::default()
        }
    }

    #[test]
    fn polish_report() {
        let entries = vec![
            entry("important", "Kasia", "Pyta o spotkanie."),
            entry("ad", "", ""),
            entry("ad", "", ""),
            entry("spam", "", ""),
        ];
        let options = ReportOptions {
            lang: "pl",
            intro: "Poczta.",
            names: 3,
            multi_account: false,
            wake_phrases: &[],
        };
        assert_eq!(
            report(&entries, &options),
            "Poczta. Ważny mail od Kasia: Pyta o spotkanie. Usunęłam ze skrzynki 2 reklamy i jeden spam."
        );
        assert_eq!(count_phrase(12, "ad", "pl"), "12 reklam");
        assert_eq!(count_phrase(22, "spam", "pl"), "22 spamy");
        let empty = ReportOptions {
            lang: "en",
            intro: "",
            names: 3,
            multi_account: false,
            wake_phrases: &[],
        };
        assert_eq!(report(&[], &empty), "Nothing new in the mail.");
    }
}
