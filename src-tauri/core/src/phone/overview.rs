//! The phone alerts at a glance for the window's "Today" panel: which sources are on, the
//! connectors' last known status and the last check - read from config.json and
//! state\phone\state.json only, never a network or model call.

use serde::Serialize;
use serde_json::{json, Value};

use crate::config::Config;
use crate::json::read_json;
use crate::paths::Paths;

#[derive(Debug, Serialize, PartialEq)]
pub struct Overview {
    pub enabled: bool,
    pub gmail: bool,
    pub gmail_status: String,
    pub accounts: usize,
    pub imap: bool,
    pub calendar: bool,
    pub calendar_status: String,
    pub last_check: f64,
    pub pending: usize,
    /// The next calendar event the reminders know of (title, RFC 3339 start, place).
    pub next_event: Option<Event>,
    /// Today's events the reminders know of (the next hours), soonest first - the day's timeline.
    pub events_today: Vec<Event>,
    /// Important mail sorted today by the watcher (the Today panel's mail card).
    pub mail_important: usize,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Event {
    pub title: String,
    pub start: String,
    pub location: String,
}

/// Today's events, soonest first.
fn events_today(st: &Value) -> Vec<Event> {
    let today = chrono::Local::now().date_naive();
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    let mut list: Vec<(chrono::DateTime<chrono::FixedOffset>, Event)> = st["cal_events"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|e| {
            chrono::DateTime::parse_from_rfc3339(e["start"].as_str()?)
                .ok()
                .map(|t| {
                    (
                        t,
                        Event {
                            title: s(&e["title"]),
                            start: s(&e["start"]),
                            location: s(&e["location"]),
                        },
                    )
                })
        })
        .filter(|(t, _)| t.with_timezone(&chrono::Local).date_naive() == today)
        .collect();
    list.sort_by_key(|(t, _)| *t);
    list.into_iter().map(|(_, e)| e).collect()
}

/// The soonest event that has not started yet.
fn next_event(st: &Value) -> Option<Event> {
    let now = chrono::Local::now();
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    st["cal_events"]
        .as_array()?
        .iter()
        .filter_map(|e| {
            chrono::DateTime::parse_from_rfc3339(e["start"].as_str()?)
                .ok()
                .map(|t| (t, e))
        })
        .filter(|(t, _)| *t > now)
        .min_by_key(|(t, _)| *t)
        .map(|(_, e)| Event {
            title: s(&e["title"]),
            start: s(&e["start"]),
            location: s(&e["location"]),
        })
}

pub fn from(cfg: &Config, st: &Value) -> Overview {
    let s = super::settings(cfg);
    Overview {
        enabled: s.enabled,
        gmail: s.gmail,
        gmail_status: st["connector"].as_str().unwrap_or("").to_string(),
        accounts: crate::mail::accounts::accounts(cfg, false).len(),
        imap: s.imap,
        calendar: s.calendar,
        calendar_status: st["calendar_connector"].as_str().unwrap_or("").to_string(),
        last_check: st["last_check"].as_f64().unwrap_or(0.0),
        pending: st["pending"].as_array().map_or(0, Vec::len),
        next_event: next_event(st),
        events_today: events_today(st),
        mail_important: 0,
    }
}

pub fn overview(paths: &Paths) -> Overview {
    let st: Value = read_json(&paths.state().join("phone").join("state.json"), json!({}));
    let mut o = from(&crate::config::load_or_default(paths), &st);
    let midnight = chrono::Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|d| d.and_local_timezone(chrono::Local).single())
        .map_or(0.0, |d| d.timestamp() as f64);
    o.mail_important = crate::mail::log::load(paths)
        .iter()
        .filter(|e| e.at >= midnight && e.category == "important")
        .count();
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sources_and_last_state() {
        let cfg = Config::new(json!({"phone_alerts": {"enabled": true, "calendar": true}}));
        let o = from(
            &cfg,
            &json!({"connector": "connected", "last_check": 12.0, "pending": [1, 2]}),
        );
        assert!(o.enabled && o.gmail && o.imap && o.calendar);
        assert_eq!(
            (
                o.gmail_status.as_str(),
                o.calendar_status.as_str(),
                o.last_check,
                o.pending,
                o.accounts
            ),
            ("connected", "", 12.0, 2, 0)
        );
    }
}
