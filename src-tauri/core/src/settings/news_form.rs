//! The work-news part of the settings (config.json "news"): Jira and Slack checks, where the news
//! goes besides the chat note and the desktop notification (which are always on), and the
//! morning review.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::Config;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct NewsForm {
    pub enabled: bool,
    pub jira: bool,
    pub jira_minutes: f64,
    /// How often the Tasks board reads Jira and Confluence, in minutes.
    pub board_minutes: f64,
    /// Keep the knowledge base of my Jira issues (their comments, files and Slack messages).
    pub dossiers: bool,
    pub slack: bool,
    pub slack_minutes: f64,
    /// Slack read every minute in the working hours (near real time) instead of every slack_minutes.
    pub slack_live: bool,
    pub slack_dm: bool,
    pub slack_mentions: bool,
    /// Comma-separated channel names (without #).
    pub slack_channels: String,
    /// Also said aloud on this computer (only when the user is not talking to Achaja).
    pub voice: bool,
    /// Also to the phone through Home Assistant (when phone alerts are set up).
    pub phone: bool,
    pub voice_hours: String,
    /// Background checks only between these hours (empty = always).
    pub work_hours: String,
    pub work_days_only: bool,
    pub morning: bool,
    pub morning_at: String,
}

impl Default for NewsForm {
    fn default() -> Self {
        NewsForm {
            enabled: false,
            jira: true,
            jira_minutes: 15.0,
            board_minutes: 10.0,
            dossiers: true,
            slack: true,
            slack_minutes: 5.0,
            slack_live: true,
            slack_dm: true,
            slack_mentions: true,
            slack_channels: String::new(),
            voice: false,
            phone: false,
            voice_hours: "08:00-20:00".into(),
            work_hours: "07:00-19:00".into(),
            work_days_only: true,
            morning: false,
            morning_at: "08:00".into(),
        }
    }
}

pub fn load(config: &Config) -> NewsForm {
    let defaults = NewsForm::default();
    NewsForm {
        enabled: config.bool_or("news.enabled", defaults.enabled),
        jira: config.bool_or("news.jira", defaults.jira),
        jira_minutes: config.f64_or("news.jira_minutes", defaults.jira_minutes),
        board_minutes: config.f64_or("news.board_minutes", defaults.board_minutes),
        dossiers: config.bool_or("news.dossiers", defaults.dossiers),
        slack: config.bool_or("news.slack", defaults.slack),
        slack_minutes: config.f64_or("news.slack_minutes", defaults.slack_minutes),
        slack_live: config.bool_or("news.slack_live", defaults.slack_live),
        slack_dm: config.bool_or("news.slack_dm", defaults.slack_dm),
        slack_mentions: config.bool_or("news.slack_mentions", defaults.slack_mentions),
        slack_channels: config.strs("news.slack_channels").join(", "),
        voice: config.bool_or("news.voice", defaults.voice),
        phone: config.bool_or("news.phone", defaults.phone),
        voice_hours: config.str_or("news.voice_hours", &defaults.voice_hours),
        work_hours: config.str_or("news.work_hours", &defaults.work_hours),
        work_days_only: config.bool_or("news.work_days_only", defaults.work_days_only),
        morning: config.bool_or("news.morning", defaults.morning),
        morning_at: config.str_or("news.morning_at", &defaults.morning_at),
    }
}

/// "#ogólne, dev ,, #dev" -> ["ogólne", "dev"].
pub fn channels(list: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for channel in list
        .replace('\n', ",")
        .split(',')
        .map(|x| x.trim().trim_start_matches('#').trim().to_lowercase())
        .filter(|x| !x.is_empty())
    {
        if !out.contains(&channel) {
            out.push(channel);
        }
    }
    out
}

pub fn apply(config: &mut Value, form: &NewsForm) {
    let mut news = config["news"].as_object().cloned().unwrap_or_default();
    for (key, value) in [
        ("enabled", json!(form.enabled)),
        ("jira", json!(form.jira)),
        ("jira_minutes", json!(form.jira_minutes.clamp(5.0, 240.0))),
        ("board_minutes", json!(form.board_minutes.clamp(5.0, 240.0))),
        ("dossiers", json!(form.dossiers)),
        ("slack", json!(form.slack)),
        ("slack_minutes", json!(form.slack_minutes.clamp(2.0, 120.0))),
        ("slack_live", json!(form.slack_live)),
        ("slack_dm", json!(form.slack_dm)),
        ("slack_mentions", json!(form.slack_mentions)),
        ("slack_channels", json!(channels(&form.slack_channels))),
        ("voice", json!(form.voice)),
        ("phone", json!(form.phone)),
        ("voice_hours", json!(form.voice_hours.trim())),
        ("work_hours", json!(form.work_hours.trim())),
        ("work_days_only", json!(form.work_days_only)),
        ("morning", json!(form.morning)),
        ("morning_at", json!(form.morning_at.trim())),
    ] {
        news.insert(key.into(), value);
    }
    config["news"] = Value::Object(news);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_with_limits_and_clean_channels() {
        let mut config = json!({"news": {"model": "haiku"}});
        let form = NewsForm {
            enabled: true,
            slack_minutes: 0.5,
            slack_channels: "#Dev, ogólne,,#dev".into(),
            ..NewsForm::default()
        };
        apply(&mut config, &form);
        assert_eq!(config["news"]["model"], "haiku", "keys the form does not show stay");
        assert_eq!(config["news"]["slack_minutes"], 2.0);
        assert_eq!(config["news"]["board_minutes"], 10.0);
        assert_eq!(config["news"]["slack_channels"], json!(["dev", "ogólne"]));
        let back = load(&Config::new(config));
        assert!(back.enabled && back.slack_dm);
        assert_eq!(back.slack_channels, "dev, ogólne");
    }
}
