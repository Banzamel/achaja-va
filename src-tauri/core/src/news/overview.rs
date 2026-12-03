//! Work news at a glance for the window's "Today" panel: which sources are on, their connectors'
//! last known status, the last check and the newest items - from config.json and
//! state\news\state.json only, never a network or model call.

use serde::Serialize;
use serde_json::Value;

use crate::config::Config;
use crate::paths::Paths;

const RECENT_SHOWN: usize = 5;
const OPEN_SHOWN: usize = 6;

#[derive(Debug, Serialize, PartialEq)]
pub struct Recent {
    pub source: String,
    pub title: String,
    pub text: String,
    /// The message as written (empty for older items and changes without text).
    pub original: String,
    pub at: f64,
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
    /// My open Jira issues from the last check: key, title, due.
    pub open_issues: Vec<Issue>,
    /// When the quiet hours start ("22:00"), empty when there are none - for the day's timeline.
    pub quiet_from: String,
    /// The hours the news are checked in ("07:00-19:00", empty = always): the cards say when.
    pub work_hours: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Issue {
    pub key: String,
    pub title: String,
    pub due: String,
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
            at: alert["at"].as_f64().unwrap_or(0.0),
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
        open_issues: state["jira_open"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .take(OPEN_SHOWN)
            .map(|issue| Issue {
                key: string(&issue["key"]),
                title: string(&issue["title"]),
                due: string(&issue["due"]),
            })
            .collect(),
    }
}

pub fn overview(paths: &Paths) -> Overview {
    from(&crate::config::load_or_default(paths), &super::check::state(paths))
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
    }
}
