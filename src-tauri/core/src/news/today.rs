//! `achaja news today`: what Achaja already knows about today's work, so a question in the
//! afternoon ("what's on in Jira?") starts from it and fetches only what changed since - the
//! morning review's report (when it ran today), the news found after it, and the issues where, by
//! the knowledge base, someone waits for the user.

use chrono::TimeZone;

use crate::paths::Paths;

const WAITING_SHOWN: usize = 10;

/// (when the morning review ran today, its report).
fn morning(paths: &Paths) -> Option<(f64, String)> {
    let item = super::morning::ours(paths).into_iter().next()?;
    let at = crate::plan::jobs::last_report_mtime(paths, item.id);
    let today = chrono::Local::now().date_naive();
    let ran = chrono::Local.timestamp_opt(at as i64, 0).single()?.date_naive();
    (ran == today).then(|| crate::plan::jobs::last_report(paths, item.id).map(|report| (at, report)))?
}

/// My unfinished issues where someone waits for me, from the knowledge base.
fn waiting(paths: &Paths) -> String {
    let board = super::board::load(paths);
    let open = |key: &str| {
        board
            .issues
            .iter()
            .any(|issue| issue.key == key && issue.category != super::board::DONE)
    };
    let rows: String = crate::knowledge::issue::store::all(paths)
        .iter()
        .filter(|dossier| !dossier.waiting.is_empty() && open(&dossier.key))
        .take(WAITING_SHOWN)
        .map(|dossier| format!("- {}\n", crate::knowledge::issue::report::row(dossier)))
        .collect();
    if rows.is_empty() {
        return rows;
    }
    format!("\nZadania, w ktorych ktos na mnie czeka (caly kontekst: achaja knowledge issue <klucz>):\n{rows}")
}

pub fn text(paths: &Paths) -> String {
    let start_of_day = chrono::Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|midnight| chrono::Local.from_local_datetime(&midnight).single())
        .map_or(0.0, |midnight| midnight.timestamp() as f64);
    let mut out = String::new();
    let since = match morning(paths) {
        Some((at, report)) => {
            out += &format!(
                "Poranny przeglad z {}:\n{}\n\n",
                crate::plan::schedule::from_ts(at).format("%H:%M"),
                report.trim()
            );
            at
        }
        None => {
            out += "Dzis nie bylo jeszcze porannego przegladu.\n\n";
            start_of_day
        }
    };
    let state = super::check::state(paths);
    let recent: Vec<_> = state["recent"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|alert| alert["at"].as_f64().unwrap_or(0.0) >= since)
        .collect();
    if recent.is_empty() {
        out += "Od tego czasu brak nowosci z Jiry i Slacka.\n";
    } else {
        out += "Nowosci od tego czasu:\n";
        for alert in &recent {
            let when = crate::plan::schedule::from_ts(alert["at"].as_f64().unwrap_or(0.0)).format("%H:%M");
            out += &format!(
                "- {when} {} | {}\n",
                alert["title"].as_str().unwrap_or(""),
                alert["text"].as_str().unwrap_or("")
            );
        }
    }
    out += &waiting(paths);
    let from = crate::plan::schedule::from_ts(since).format("%Y/%m/%d %H:%M");
    out += &format!("\nSzukajac w Jirze lub na Slacku, pytaj tylko o zmiany od {from} (JQL: updated >= \"{from}\").\n");
    out
}

pub fn print(paths: &Paths) {
    print!("{}", text(paths));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_review_starts_from_midnight() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let report = text(&paths);
        assert!(report.contains("nie bylo jeszcze porannego przegladu"));
        assert!(report.contains("00:00"));
    }
}
