//! One step of filling the knowledge base: the next few issues of the queue. In the working hours
//! and while the plan's limits allow it, or to the end once "Synchronize" was pressed. Messages found
//! on Slack that the news checks did not see (a channel I do not watch) become news too.

use serde_json::{json, Value};

use super::fetch::{self, Reading};
use super::{apply, queue};
use crate::config::Config;
use crate::json::now;
use crate::knowledge::issue::model::{Dossier, Message};
use crate::knowledge::issue::store;
use crate::news::board::{self, Board, Issue, REFRESH};
use crate::news::{check, progress, rounds, Settings};
use crate::paths::Paths;

/// Issues per run: more would make the answer too long for one go.
const BATCH: usize = 3;
/// "Synchronize" searches Slack again when the last search is older than this.
const ASKED_SLACK_SECS: f64 = 3600.0;

#[derive(Default)]
pub struct Step {
    /// More issues wait: go on without the usual minute's break.
    pub more: bool,
    pub alerts: Vec<Value>,
}

struct Batch<'a> {
    board: &'a Board,
    issues: Vec<&'a Issue>,
    slack: bool,
}

/// How old a search of Slack may get; None when Slack is off or not connected.
fn slack_every(paths: &Paths, settings: &Settings, asked: bool) -> Option<f64> {
    let inventory = crate::connectors::inventory::load(paths);
    let readable = settings.slack && inventory.status("slack") == Some("connected");
    readable.then_some(if asked {
        ASKED_SLACK_SECS
    } else {
        settings.dossier_slack_every
    })
}

fn alert(dossier: &Dossier, message: &Message, lang: &str) -> Option<Value> {
    let item = json!({"from": message.from, "where": message.place, "original": message.text, "link": message.link,
        "matter": if lang == "pl" { format!("pisze o zadaniu {}", dossier.key) } else { format!("writes about {}", dossier.key) }});
    let mut alert = crate::news::alert::from_slack(&item, lang)?;
    alert["issue"] = json!(dossier.key);
    Some(alert)
}

/// The messages worth telling: not at the first search of an issue (they are history), not known
/// to the news checks, and the newest one only.
fn news_of(dossier: &Dossier, added: &[Message], searched_before: f64, seen: &[String], lang: &str) -> Option<Value> {
    if searched_before <= 0.0 {
        return None;
    }
    let newest = added
        .iter()
        .filter(|message| message.at > searched_before && !seen.contains(&message.id))
        .max_by(|a, b| a.at.total_cmp(&b.at))?;
    alert(dossier, newest, lang)
}

/// The issue's dossier with what the board knows now.
fn current(paths: &Paths, board: &Board, issue: &Issue) -> Dossier {
    let mut dossier = store::load(paths, &issue.key).unwrap_or_default();
    apply::board_facts(&mut dossier, board, issue);
    dossier
}

/// Saves what the reading started at `started` found about each issue; returns what is worth telling.
fn take(paths: &Paths, batch: &Batch, reading: Option<&Reading>, started: f64, lang: &str) -> Vec<Value> {
    let seen = check::strings(&check::state(paths)["slack"]["seen"]);
    let mut alerts = Vec::new();
    for issue in &batch.issues {
        // loaded again: a message or a note may have come while the model worked
        let mut dossier = current(paths, batch.board, issue);
        dossier.tried = now();
        if batch.slack {
            dossier.slack_tried = now();
        }
        let same = |item: &&Value| item["key"].as_str() == Some(issue.key.as_str()) && item["read"] == json!(true);
        let found = reading.and_then(|reading| reading.issues.iter().find(same).map(|found| (found, reading.slack)));
        if let Some((found, slack)) = found {
            let searched_before = dossier.slack_at;
            let added = apply::apply(&mut dossier, &batch.board.site, found, slack, started);
            apply::mark_read(&mut dossier, issue);
            // so that this attempt does not look like a failed one
            dossier.tried = started;
            alerts.extend(news_of(&dossier, &added, searched_before, &seen, lang));
        }
        if let Err(error) = store::save(paths, &dossier) {
            check::log(paths, &format!("Baza wiedzy zadan: zapis nieudany ({error})."));
        }
    }
    alerts
}

/// Reads the batch and saves what it found; None when the run did not work at all.
fn read(paths: &Paths, settings: &Settings, batch: &Batch, lang: &str) -> Option<Vec<Value>> {
    let started = now();
    let known: Vec<Dossier> = batch
        .issues
        .iter()
        .map(|issue| current(paths, batch.board, issue))
        .collect();
    let cloud_id = &batch.board.cloud_id;
    let reading = fetch::fetch(paths, &settings.model, lang, cloud_id, &known, batch.slack);
    let alerts = take(paths, batch, reading.as_ref(), started, lang);
    reading.map(|_| alerts)
}

/// True when the step may run now: asked for by the user, or in the background's own time.
fn allowed(paths: &Paths, settings: &Settings, asked: bool) -> bool {
    asked || (check::working(settings, chrono::Local::now()) && crate::tokens::guard::jobs_paused_now(paths).is_none())
}

pub fn run(paths: &Paths, config: &Config) -> Step {
    let settings = crate::news::settings(config);
    let board = board::load(paths);
    let connected = settings.jira && rounds::worth_asking(paths, "atlassian");
    if !settings.dossiers || !connected || board.cloud_id.is_empty() {
        progress::pause(paths);
        return Step::default();
    }
    let asked = crate::state::at(paths, REFRESH) > progress::load(paths).finished;
    let slack = slack_every(paths, &settings, asked);
    let waiting = queue::waiting(&board, &store::all(paths), now(), slack);
    if waiting.is_empty() {
        // the file is touched only when something ends here
        if asked || progress::load(paths).total > 0 {
            progress::finish(paths);
        }
        progress::pause(paths);
        return Step::default();
    }
    if !allowed(paths, &settings, asked) {
        progress::pause(paths);
        return Step::default();
    }
    let keys: Vec<String> = waiting.iter().take(BATCH).cloned().collect();
    let batch = Batch {
        board: &board,
        issues: board.issues.iter().filter(|issue| keys.contains(&issue.key)).collect(),
        slack: slack.is_some(),
    };
    progress::issues(paths, &keys, waiting.len());
    let alerts = read(paths, &settings, &batch, crate::mail::accounts::lang(config));
    progress::advance(paths, keys.len());
    let result = if alerts.is_some() { "odczytane" } else { "bez odczytu" };
    check::log(
        paths,
        &format!(
            "Baza wiedzy zadan: {} {result}, zostalo {}.",
            keys.join(", "),
            waiting.len() - keys.len()
        ),
    );
    Step {
        // Claude or the network does not work: the next try after the usual break
        more: alerts.is_some(),
        alerts: alerts.unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, at: f64) -> Message {
        Message {
            id: id.into(),
            at,
            from: "Ola".into(),
            place: "dev".into(),
            text: "Stoi".into(),
            ..Message::default()
        }
    }

    #[test]
    fn tells_only_the_newest_unseen_message() {
        let dossier = Dossier {
            key: "A-1".into(),
            ..Dossier::default()
        };
        let added = [
            message("C:110", 110.0),
            message("C:120", 120.0),
            message("C:130", 130.0),
        ];
        let seen = ["C:130".to_string()];
        let news = news_of(&dossier, &added, 100.0, &seen, "pl").unwrap();
        assert_eq!(
            (&news["issue"], &news["text"]),
            (&json!("A-1"), &json!("Pisze o zadaniu A-1"))
        );
        assert!(
            news_of(&dossier, &added, 0.0, &seen, "pl").is_none(),
            "history is no news"
        );
        assert!(news_of(&dossier, &added, 200.0, &seen, "pl").is_none());
    }

    #[test]
    fn a_read_issue_leaves_the_queue_and_a_failed_one_waits() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let issue = |key: &str| Issue {
            key: key.into(),
            title: format!("Tytul {key}"),
            relation: "assigned".into(),
            updated: "2026-12-10T10:00:00".into(),
            ..Issue::default()
        };
        let mut board = Board {
            issues: vec![issue("A-1"), issue("A-2")],
            ..Board::default()
        };
        let left = |board: &Board| queue::waiting(board, &store::all(&paths), now(), Some(3600.0));
        assert_eq!(left(&board), ["A-1", "A-2"]);

        let batch = Batch {
            board: &board,
            issues: board.issues.iter().collect(),
            slack: true,
        };
        // Slack did not work, A-2 could not be read
        let reading = Reading {
            slack: false,
            issues: vec![
                json!({"key": "A-1", "read": true, "summary": "Trwa."}),
                json!({"key": "A-2", "read": false}),
            ],
        };
        assert!(take(&paths, &batch, Some(&reading), now(), "pl").is_empty());
        let first = store::load(&paths, "A-1").unwrap();
        assert_eq!((first.summary.as_str(), first.title.as_str()), ("Trwa.", "Tytul A-1"));
        assert_eq!(first.slack_at, 0.0, "searched again later");
        assert!(left(&board).is_empty(), "no endless loop");

        board.issues[0].updated = "2026-12-11T09:00:00".into();
        assert_eq!(left(&board), ["A-1"]);
    }

    #[test]
    fn does_nothing_without_a_board() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let step = run(&paths, &Config::new(json!({})));
        assert!(!step.more && step.alerts.is_empty());
    }
}
