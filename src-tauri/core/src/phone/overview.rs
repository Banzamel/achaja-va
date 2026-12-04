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
    /// The events still to come in the next days, soonest first (the Today card's list).
    pub upcoming: Vec<Event>,
    /// Today's events the reminders know of (the next hours), soonest first - the day's timeline.
    pub events_today: Vec<Event>,
    /// The events from yesterday to five days ahead, past ones too, in order - the calendar card.
    pub week: Vec<Event>,
    /// Important mail today: sorted by the watcher plus Gmail's (the Today panel's mail card).
    pub mail_important: usize,
    /// Today's important mail, newest first: who and about what (the Mail card's list).
    pub mail_today: Vec<Mail>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Mail {
    pub title: String,
    pub text: String,
    pub at: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Event {
    pub title: String,
    pub start: String,
    pub location: String,
    /// The details window: the end, what it is for, who comes and the call link (may be empty).
    pub end: String,
    pub about: String,
    pub people: String,
    pub link: String,
    /// The event's page in Google Calendar (may be empty).
    pub url: String,
}

type Start = chrono::DateTime<chrono::FixedOffset>;

fn text(value: &Value) -> String {
    value.as_str().unwrap_or("").to_string()
}

/// The remembered events with their parsed start; events without a valid start are left out.
fn starts(state: &Value) -> Vec<(Start, Event)> {
    let events = state["cal_events"].as_array().cloned().unwrap_or_default();
    events
        .iter()
        .filter_map(|event| {
            let start = chrono::DateTime::parse_from_rfc3339(event["start"].as_str()?).ok()?;
            let event = Event {
                title: text(&event["title"]),
                start: text(&event["start"]),
                location: text(&event["location"]),
                end: text(&event["end"]),
                about: text(&event["about"]),
                people: text(&event["people"]),
                link: text(&event["link"]),
                url: text(&event["url"]),
            };
            Some((start, event))
        })
        .collect()
}

/// Today's events, soonest first.
fn events_today(state: &Value) -> Vec<Event> {
    let today = chrono::Local::now().date_naive();
    let mut list: Vec<(Start, Event)> = starts(state)
        .into_iter()
        .filter(|(start, _)| start.with_timezone(&chrono::Local).date_naive() == today)
        .collect();
    list.sort_by_key(|(start, _)| *start);
    list.into_iter().map(|(_, event)| event).collect()
}

/// Every remembered event, in order (the fetch reads yesterday to five days ahead).
fn week(state: &Value) -> Vec<Event> {
    let mut list = starts(state);
    list.sort_by_key(|(start, _)| *start);
    list.into_iter().map(|(_, event)| event).collect()
}

/// Events handed to the Today card (it skips untitled ones and shows four).
const UPCOMING_SHOWN: usize = 8;

/// The events that have not started yet, soonest first.
fn upcoming(state: &Value) -> Vec<Event> {
    let now = chrono::Local::now();
    let mut list: Vec<(Start, Event)> = starts(state).into_iter().filter(|(start, _)| *start > now).collect();
    list.sort_by_key(|(start, _)| *start);
    list.into_iter().take(UPCOMING_SHOWN).map(|(_, event)| event).collect()
}

pub fn from(config: &Config, state: &Value) -> Overview {
    let settings = super::settings(config);
    Overview {
        enabled: settings.enabled,
        gmail: settings.gmail,
        gmail_status: text(&state["connector"]),
        accounts: crate::mail::accounts::accounts(config, false).len(),
        imap: settings.imap,
        calendar: settings.calendar,
        calendar_status: text(&state["calendar_connector"]),
        last_check: state["last_check"].as_f64().unwrap_or(0.0),
        pending: state["pending"].as_array().map_or(0, Vec::len),
        next_event: upcoming(state).into_iter().next(),
        upcoming: upcoming(state),
        events_today: events_today(state),
        week: week(state),
        mail_important: 0,
        mail_today: Vec::new(),
    }
}

pub fn overview(paths: &Paths) -> Overview {
    let state: Value = read_json(&paths.state().join("phone").join("state.json"), json!({}));
    let mut overview = from(&crate::config::load_or_default(paths), &state);
    let midnight = chrono::Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|x| x.and_local_timezone(chrono::Local).single())
        .map_or(0.0, |x| x.timestamp() as f64);
    let gmail = state["important_at"].as_array().map_or(0, |times| {
        times.iter().filter(|at| at.as_f64().unwrap_or(0.0) >= midnight).count()
    });
    overview.mail_today = state["mail_recent"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|mail| mail["at"].as_f64().unwrap_or(0.0) >= midnight)
        .map(|mail| Mail {
            title: text(&mail["title"]),
            text: text(&mail["text"]),
            at: mail["at"].as_f64().unwrap_or(0.0),
        })
        .collect();
    overview.mail_important = gmail
        + crate::mail::log::load(paths)
            .iter()
            .filter(|e| e.at >= midnight && e.category == "important")
            .count();
    overview
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sources_and_last_state() {
        let config = Config::new(json!({"phone_alerts": {"enabled": true, "calendar": true}}));
        let overview = from(
            &config,
            &json!({"connector": "connected", "last_check": 12.0, "pending": [1, 2]}),
        );
        assert!(overview.enabled && overview.gmail && overview.imap && overview.calendar);
        assert_eq!(
            (
                overview.gmail_status.as_str(),
                overview.calendar_status.as_str(),
                overview.last_check,
                overview.pending,
                overview.accounts
            ),
            ("connected", "", 12.0, 2, 0)
        );
    }
}
