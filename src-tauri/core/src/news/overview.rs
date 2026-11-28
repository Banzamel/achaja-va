//! Work news at a glance for the window's "Today" panel: which sources are on, their connectors'
//! last known status, the last check and the newest items - from config.json and
//! state\news\state.json only, never a network or model call.

use serde::Serialize;
use serde_json::Value;

use crate::config::Config;
use crate::paths::Paths;

#[derive(Debug, Serialize, PartialEq)]
pub struct Recent {
    pub source: String,
    pub title: String,
    pub text: String,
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
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Issue {
    pub key: String,
    pub title: String,
    pub due: String,
}

pub fn from(cfg: &Config, st: &Value) -> Overview {
    let f = crate::settings::news_form::load(cfg);
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    let recent = st["recent"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .take(5)
        .map(|a| Recent { source: s(&a["source"]), title: s(&a["title"]), text: s(&a["text"]), at: a["at"].as_f64().unwrap_or(0.0) })
        .collect();
    Overview {
        enabled: f.enabled,
        jira: f.jira,
        jira_status: s(&st["jira"]["status"]),
        slack: f.slack,
        slack_status: s(&st["slack"]["status"]),
        morning: f.morning,
        morning_at: f.morning_at,
        last_check: st["last_check"].as_f64().unwrap_or(0.0),
        recent,
        open_issues: st["jira_open"].as_array().cloned().unwrap_or_default().iter().take(6).map(|i| Issue { key: s(&i["key"]), title: s(&i["title"]), due: s(&i["due"]) }).collect(),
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
        let cfg = Config::new(json!({"news": {"enabled": true, "morning": true}}));
        let o = from(&cfg, &json!({"jira": {"status": "connected"}, "recent": [{"source": "slack", "title": "Slack: Marek", "text": "x", "at": 5.0}]}));
        assert!(o.enabled && o.jira && o.slack && o.morning);
        assert_eq!((o.jira_status.as_str(), o.slack_status.as_str()), ("connected", ""));
        assert_eq!(o.recent[0].title, "Slack: Marek");
    }
}
