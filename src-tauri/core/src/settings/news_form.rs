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
    pub slack: bool,
    pub slack_minutes: f64,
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
            slack: true,
            slack_minutes: 5.0,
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

pub fn load(cfg: &Config) -> NewsForm {
    let d = NewsForm::default();
    NewsForm {
        enabled: cfg.bool_or("news.enabled", d.enabled),
        jira: cfg.bool_or("news.jira", d.jira),
        jira_minutes: cfg.f64_or("news.jira_minutes", d.jira_minutes),
        slack: cfg.bool_or("news.slack", d.slack),
        slack_minutes: cfg.f64_or("news.slack_minutes", d.slack_minutes),
        slack_dm: cfg.bool_or("news.slack_dm", d.slack_dm),
        slack_mentions: cfg.bool_or("news.slack_mentions", d.slack_mentions),
        slack_channels: cfg.strs("news.slack_channels").join(", "),
        voice: cfg.bool_or("news.voice", d.voice),
        phone: cfg.bool_or("news.phone", d.phone),
        voice_hours: cfg.str_or("news.voice_hours", &d.voice_hours),
        work_hours: cfg.str_or("news.work_hours", &d.work_hours),
        work_days_only: cfg.bool_or("news.work_days_only", d.work_days_only),
        morning: cfg.bool_or("news.morning", d.morning),
        morning_at: cfg.str_or("news.morning_at", &d.morning_at),
    }
}

/// "#ogólne, dev ,, #dev" -> ["ogólne", "dev"].
pub fn channels(list: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in list
        .replace('\n', ",")
        .split(',')
        .map(|c| c.trim().trim_start_matches('#').trim().to_lowercase())
        .filter(|c| !c.is_empty())
    {
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

pub fn apply(cfg: &mut Value, f: &NewsForm) {
    let mut news = cfg["news"].as_object().cloned().unwrap_or_default();
    for (k, v) in [
        ("enabled", json!(f.enabled)),
        ("jira", json!(f.jira)),
        ("jira_minutes", json!(f.jira_minutes.clamp(5.0, 240.0))),
        ("slack", json!(f.slack)),
        ("slack_minutes", json!(f.slack_minutes.clamp(2.0, 120.0))),
        ("slack_dm", json!(f.slack_dm)),
        ("slack_mentions", json!(f.slack_mentions)),
        ("slack_channels", json!(channels(&f.slack_channels))),
        ("voice", json!(f.voice)),
        ("phone", json!(f.phone)),
        ("voice_hours", json!(f.voice_hours.trim())),
        ("work_hours", json!(f.work_hours.trim())),
        ("work_days_only", json!(f.work_days_only)),
        ("morning", json!(f.morning)),
        ("morning_at", json!(f.morning_at.trim())),
    ] {
        news.insert(k.into(), v);
    }
    cfg["news"] = Value::Object(news);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_with_limits_and_clean_channels() {
        let mut cfg = json!({"news": {"model": "haiku"}});
        let f = NewsForm {
            enabled: true,
            slack_minutes: 0.5,
            slack_channels: "#Dev, ogólne,,#dev".into(),
            ..NewsForm::default()
        };
        apply(&mut cfg, &f);
        assert_eq!(cfg["news"]["model"], "haiku", "keys the form does not show stay");
        assert_eq!(cfg["news"]["slack_minutes"], 2.0);
        assert_eq!(cfg["news"]["slack_channels"], json!(["dev", "ogólne"]));
        let back = load(&Config::new(cfg));
        assert!(back.enabled && back.slack_dm);
        assert_eq!(back.slack_channels, "dev, ogólne");
    }
}
