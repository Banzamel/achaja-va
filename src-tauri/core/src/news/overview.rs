//! Work news at a glance for the window's "Today" panel: which sources are on, their connectors'
//! last known status, the last check and the newest items - from config.json and
//! state\news\state.json only, never a network or model call.

use serde::Serialize;
use serde_json::Value;

use crate::config::Config;
use crate::knowledge::issue::model::Dossier;
use crate::paths::Paths;

/// All the news kept (deliver::RECENT_KEPT): the window picks the Slack ones out of them.
const RECENT_SHOWN: usize = 30;
/// The Jira card scrolls, so its list may be long.
const OPEN_SHOWN: usize = 30;
/// The Start screen lists what waits for me; more would bury the rest of the queue.
const WAITING_SHOWN: usize = 10;

#[derive(Debug, Serialize, PartialEq)]
pub struct Recent {
    pub source: String,
    pub title: String,
    pub text: String,
    /// The message as written (empty for older items and changes without text).
    pub original: String,
    /// A Slack message's permalink (empty for Jira and older news).
    pub url: String,
    pub at: f64,
    /// The message's id (channel:ts), so the window can mark it handled; empty for Jira.
    pub id: String,
    /// The sender waits for an answer.
    pub reply: bool,
    /// "high", "normal" or "low" (older news: "normal").
    pub urgency: String,
    /// A ready answer or the next step, written by the check (empty when none).
    pub suggestion: String,
}

/// A Jira issue where someone waits for me, from its dossier in the knowledge base.
#[derive(Debug, Serialize, PartialEq)]
pub struct Waiting {
    pub key: String,
    pub title: String,
    pub url: String,
    /// Who waits and for what.
    pub waiting: String,
    /// The suggested next step (may be empty).
    pub next: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Overview {
    pub enabled: bool,
    pub jira: bool,
    pub jira_status: String,
    pub slack: bool,
    pub slack_status: String,
    pub morning: bool,
    pub morning_at: String,
    pub last_check: f64,
    pub recent: Vec<Recent>,
    /// Issues where someone mentioned me (newest first), then my open Jira issues from the last check.
    pub open_issues: Vec<Issue>,
    /// When the quiet hours start ("22:00"), empty when there are none - for the day's timeline.
    pub quiet_from: String,
    /// The hours the news are checked in ("07:00-19:00", empty = always): the cards say when.
    pub work_hours: String,
    /// My issues where someone waits for me (the Start screen's queue).
    pub waiting: Vec<Waiting>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Issue {
    pub key: String,
    pub title: String,
    pub due: String,
    pub status: String,
    pub priority: String,
    /// The issue in the browser (empty while the site is not known yet).
    pub url: String,
    /// Who mentioned me there and what they wrote (empty: just one of my open issues).
    pub mention_by: String,
    pub mention_text: String,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or("").to_string()
}

/// The mentions first, then my open issues; one row per issue, a mention on an open one joins it.
fn issues(state: &Value) -> Vec<Issue> {
    let site = text(&state["jira"]["site"]);
    let mentions = state["jira_mentions"].as_array().cloned().unwrap_or_default();
    let open = state["jira_open"].as_array().cloned().unwrap_or_default();
    let mention_of = |key: &str| {
        mentions
            .iter()
            .find(|mention| mention["key"].as_str() == Some(key))
            .cloned()
    };
    let open_keys: Vec<String> = open.iter().map(|issue| text(&issue["key"])).collect();
    let row = |issue: &Value, mention: Option<Value>| {
        let key = text(&issue["key"]);
        let mention = mention.unwrap_or(Value::Null);
        Issue {
            url: super::mentions::link(&site, &key),
            key,
            title: text(&issue["title"]),
            due: text(&issue["due"]),
            status: text(&issue["status"]),
            priority: text(&issue["priority"]),
            mention_by: text(&mention["who"]),
            mention_text: text(&mention["original"]),
        }
    };
    let lone = mentions
        .iter()
        .filter(|mention| !open_keys.contains(&text(&mention["key"])))
        .map(|mention| row(mention, Some(mention.clone())));
    let mine = open.iter().map(|issue| row(issue, mention_of(&text(&issue["key"]))));
    lone.chain(mine).take(OPEN_SHOWN).collect()
}

/// The start of the one quiet-hours range: mail.quiet_hours, or the end of news.voice_hours.
pub fn quiet_from(config: &Config) -> String {
    let quiet = config.str_or("mail.quiet_hours", "");
    if let Some((from, _)) = quiet
        .split_once('-')
        .filter(|(start, end)| !start.trim().is_empty() && !end.trim().is_empty())
    {
        return from.trim().to_string();
    }
    let speak = config.str_or("news.voice_hours", "");
    speak
        .split_once('-')
        .map(|(_, to)| to.trim().to_string())
        .unwrap_or_default()
}

pub fn from(config: &Config, state: &Value) -> Overview {
    let form = crate::settings::news_form::load(config);
    let string = |value: &Value| value.as_str().unwrap_or("").to_string();
    let recent = state["recent"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .take(RECENT_SHOWN)
        .map(|alert| Recent {
            source: string(&alert["source"]),
            title: string(&alert["title"]),
            text: string(&alert["text"]),
            original: string(&alert["original"]),
            url: string(&alert["url"]),
            at: alert["at"].as_f64().unwrap_or(0.0),
            id: string(&alert["id"]),
            reply: alert["reply"].as_bool().unwrap_or(false),
            urgency: alert["urgency"].as_str().unwrap_or("normal").to_string(),
            suggestion: string(&alert["suggestion"]),
        })
        .collect();
    Overview {
        enabled: form.enabled,
        jira: form.jira,
        jira_status: string(&state["jira"]["status"]),
        slack: form.slack,
        slack_status: string(&state["slack"]["status"]),
        morning: form.morning,
        morning_at: form.morning_at,
        last_check: state["last_check"].as_f64().unwrap_or(0.0),
        recent,
        quiet_from: quiet_from(config),
        work_hours: config.str_or("news.work_hours", "07:00-19:00"),
        open_issues: issues(state),
        waiting: Vec::new(),
    }
}

/// The dossiers where someone still waits for me (the summary leaves it empty once I answered).
pub fn waiting(dossiers: &[Dossier]) -> Vec<Waiting> {
    dossiers
        .iter()
        .filter(|dossier| !dossier.waiting.trim().is_empty())
        .take(WAITING_SHOWN)
        .map(|dossier| Waiting {
            key: dossier.key.clone(),
            title: dossier.title.clone(),
            url: dossier.url.clone(),
            waiting: dossier.waiting.clone(),
            next: dossier.next.clone(),
        })
        .collect()
}

pub fn overview(paths: &Paths) -> Overview {
    let mut overview = from(&crate::config::load_or_default(paths), &super::check::state(paths));
    overview.waiting = waiting(&crate::knowledge::issue::store::all(paths));
    overview
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_settings_and_state() {
        let config = Config::new(json!({"news": {"enabled": true, "morning": true}}));
        let overview = from(
            &config,
            &json!({"jira": {"status": "connected"}, "recent": [{"source": "slack", "title": "Slack: Marek", "text": "x", "at": 5.0}]}),
        );
        assert!(overview.enabled && overview.jira && overview.slack && overview.morning);
        assert_eq!(
            (overview.jira_status.as_str(), overview.slack_status.as_str()),
            ("connected", "")
        );
        assert_eq!(overview.recent[0].title, "Slack: Marek");
        assert_eq!(
            (overview.recent[0].reply, overview.recent[0].urgency.as_str()),
            (false, "normal")
        );
    }

    #[test]
    fn waiting_lists_only_issues_with_someone_waiting() {
        let dossier = |key: &str, waiting: &str| Dossier {
            key: key.into(),
            waiting: waiting.into(),
            ..Dossier::default()
        };
        let rows = waiting(&[dossier("A-1", ""), dossier("A-2", "Ola czeka na opis")]);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            (rows[0].key.as_str(), rows[0].waiting.as_str()),
            ("A-2", "Ola czeka na opis")
        );
    }

    #[test]
    fn mentions_come_first_and_join_open_issues() {
        let state = json!({
            "jira": {"site": "https://firma.atlassian.net"},
            "jira_open": [{"key": "A-1", "title": "Moje", "due": "", "status": "W toku", "priority": "High"}, {"key": "A-2", "title": "Drugie", "due": ""}],
            "jira_mentions": [{"key": "B-7", "title": "Cudze", "who": "Kasia", "original": "@ty zerknij"}, {"key": "A-2", "title": "Drugie", "who": "Marek", "original": "?"}]
        });
        let rows = issues(&state);
        let keys: Vec<&str> = rows.iter().map(|row| row.key.as_str()).collect();
        assert_eq!(keys, ["B-7", "A-1", "A-2"]);
        assert_eq!(
            (rows[0].mention_by.as_str(), rows[0].url.as_str()),
            ("Kasia", "https://firma.atlassian.net/browse/B-7")
        );
        assert_eq!((rows[1].status.as_str(), rows[1].mention_by.as_str()), ("W toku", ""));
        assert_eq!(rows[2].mention_by, "Marek");
    }
}
