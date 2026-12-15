//! The Jira board for the window's Tasks section, from the files only: the issues with their links,
//! who mentioned me (the news checks know it) and why there may be nothing to show.

use serde::Serialize;

use super::model::{Issue, Page, Status, INVOLVED, MENTIONED};
use super::{edits, store, REFRESH};
use crate::json::now;
use crate::knowledge::issue::{model::Dossier, store as knowledge};
use crate::news::progress::{self, Progress};
use crate::news::{check, mentions};
use crate::paths::Paths;

/// Past this a requested reading is not coming (the news loop is not running).
/// Longer than one batch of the knowledge base, which a request waits for.
const SYNCING_SECS: f64 = 300.0;

/// What the knowledge base has about an issue, for its card.
#[derive(Debug, Default, Serialize, PartialEq)]
pub struct Known {
    pub summary: String,
    pub waiting: String,
    pub comments: usize,
    pub files: usize,
    pub messages: usize,
}

impl From<&Dossier> for Known {
    fn from(dossier: &Dossier) -> Known {
        Known {
            summary: dossier.summary.clone(),
            waiting: dossier.waiting.clone(),
            comments: dossier.comments.len(),
            files: dossier.files.len(),
            messages: dossier.messages.len(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct IssueView {
    pub key: String,
    pub title: String,
    pub status: String,
    pub category: String,
    pub relation: String,
    pub assignee: String,
    pub reporter: String,
    pub priority: String,
    pub due: String,
    pub pages: Vec<Page>,
    /// The issue in the browser (empty while the site is not known).
    pub url: String,
    pub mention_by: String,
    /// None: nothing about it in the knowledge base yet.
    pub known: Option<Known>,
}

#[derive(Debug, Serialize)]
pub struct BoardView {
    /// off (work news or Jira is off) | disconnected (no Atlassian connector) | ok
    pub state: String,
    pub synced: f64,
    pub syncing: bool,
    /// The step being read now (None: nothing is).
    pub progress: Option<Progress>,
    /// The last attempt did not work; the board shows the one before.
    pub failed: bool,
    pub statuses: Vec<Status>,
    pub issues: Vec<IssueView>,
}

fn row(issue: Issue, site: &str, mention_by: Option<String>, known: Option<Known>) -> IssueView {
    // being mentioned says more than only watching or reporting the issue
    let lifted = mention_by.is_some() && issue.relation == INVOLVED;
    IssueView {
        url: mentions::link(site, &issue.key),
        relation: if lifted { MENTIONED.to_string() } else { issue.relation },
        mention_by: mention_by.unwrap_or_default(),
        key: issue.key,
        title: issue.title,
        status: issue.status,
        category: issue.category,
        assignee: issue.assignee,
        reporter: issue.reporter,
        priority: issue.priority,
        due: issue.due,
        pages: issue.pages,
        known,
    }
}

fn source_state(paths: &Paths) -> &'static str {
    let settings = crate::news::settings(&crate::config::load_or_default(paths));
    let inventory = crate::connectors::inventory::load(paths);
    if !settings.enabled || !settings.jira {
        "off"
    } else if inventory.at > 0.0 && inventory.status("atlassian") != Some("connected") {
        "disconnected"
    } else {
        "ok"
    }
}

pub fn view(paths: &Paths) -> BoardView {
    let mut board = store::load(paths);
    edits::apply(&mut board, &edits::load(paths));
    let asked = crate::state::at(paths, REFRESH);
    let news = check::state(paths);
    let mentioned = news["jira_mentions"].as_array().cloned().unwrap_or_default();
    let mention_of = |key: &str| {
        mentioned
            .iter()
            .find(|mention| mention["key"].as_str() == Some(key))
            .map(|mention| mention["who"].as_str().unwrap_or("").to_string())
    };
    let dossiers = knowledge::all(paths);
    let known_of = |key: &str| dossiers.iter().find(|dossier| dossier.key == key).map(Known::from);
    let issues = board
        .issues
        .into_iter()
        .map(|issue| {
            let mention = mention_of(&issue.key);
            let known = known_of(&issue.key);
            row(issue, &board.site, mention, known)
        })
        .collect();
    BoardView {
        state: source_state(paths).to_string(),
        synced: board.synced,
        progress: progress::shown(paths),
        syncing: asked > board.tried && now() - asked < SYNCING_SECS,
        failed: board.tried > board.synced,
        statuses: board.statuses,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mention_lifts_a_watched_issue_only() {
        let issue = |relation: &str| Issue {
            key: "A-1".into(),
            relation: relation.into(),
            ..Issue::default()
        };
        let site = "https://firma.atlassian.net";
        let watched = row(issue("involved"), site, Some("Kasia".into()), None);
        assert_eq!(
            (watched.relation.as_str(), watched.mention_by.as_str()),
            ("mentioned", "Kasia")
        );
        assert_eq!(watched.url, "https://firma.atlassian.net/browse/A-1");
        assert_eq!(
            row(issue("assigned"), site, Some("Kasia".into()), None).relation,
            "assigned"
        );
        assert_eq!(row(issue("involved"), site, None, None).relation, "involved");
    }

    #[test]
    fn off_until_work_news_are_on() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let view = view(&paths);
        assert_eq!(view.state, "off");
        assert!(!view.syncing && !view.failed && view.issues.is_empty());
    }
}
