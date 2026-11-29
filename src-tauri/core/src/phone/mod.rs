//! Important mail and calendar reminders on the phone: a push and a spoken message through the
//! Home Assistant app. Two independent mail sources: Gmail through the claude.ai Gmail connector
//! (a separate `claude -p` with two read-only tools) and the mail accounts from the settings
//! (IMAP, read-only) - either works without the other. Calendar reminders come only through the
//! Google Calendar connector. The text on the phone is built here from the model's JSON fields,
//! with links, addresses and long numbers removed.

mod calendar;
mod check;
mod gmail;
mod inbox;
pub mod overview;

use clap::Subcommand;
use serde_json::{json, Value};

use crate::config::Config;
use crate::error::{AppError, Result};
use crate::homeassistant::client::Ha;
use crate::mail::neutral::neutral;
use crate::paths::Paths;

pub use check::{check, run_loop};

#[derive(Debug, Subcommand)]
pub enum PhoneCmd {
    /// Ustawienia, konektor, ostatnie sprawdzenie
    Status,
    /// Proba na telefonie
    Test {
        #[arg(long, default_value = "To próba powiadomienia głosowego.")]
        text: String,
        #[arg(long)]
        voice_only: bool,
        #[arg(long)]
        push_only: bool,
    },
    /// Jedno sprawdzenie teraz
    Once,
    /// Petla w tle (uruchamia ja Achaja)
    Run,
}

#[derive(Debug, Clone)]
pub struct Settings {
    /// Alerts go to the phone (Home Assistant); without it they are desktop notifications.
    pub enabled: bool,
    pub service: String,
    pub interval: f64,
    pub voice: bool,
    pub push: bool,
    pub voice_hours: String,
    pub model: String,
    pub imap: bool,
    pub media_stream: String,
    /// Gmail through the claude.ai connector.
    pub gmail: bool,
    /// Reminders before Google Calendar events (connector only), calendar_minutes before.
    pub calendar: bool,
    pub calendar_minutes: f64,
}

pub fn settings(config: &Config) -> Settings {
    let service = config.str_or("phone_alerts.notify_service", "");
    Settings {
        enabled: config.bool_or("phone_alerts.enabled", false),
        service: service.strip_prefix("notify.").unwrap_or(&service).to_string(),
        interval: config.f64_or("phone_alerts.interval_minutes", 5.0).max(1.0),
        voice: config.bool_or("phone_alerts.voice", true),
        push: config.bool_or("phone_alerts.push", true),
        voice_hours: config.str_or("phone_alerts.voice_hours", "08:00-22:00"),
        model: config.str_or("phone_alerts.model", "haiku"),
        imap: config.bool_or("phone_alerts.imap", true),
        media_stream: config.str_or("phone_alerts.media_stream", "alarm_stream_max"),
        gmail: config.bool_or("phone_alerts.gmail", true),
        calendar: config.bool_or("phone_alerts.calendar", true),
        calendar_minutes: config.f64_or("phone_alerts.calendar_minutes", 15.0).clamp(1.0, 120.0),
    }
}

impl Settings {
    /// The checks run for the Today cards (calendar, important mail) even without a phone.
    pub fn runs(&self) -> bool {
        self.enabled || self.gmail || self.calendar || self.imap
    }

    /// A phone to send to: Home Assistant's notify service is set.
    pub fn to_phone(&self) -> bool {
        self.enabled && !self.service.is_empty()
    }
}

/// What a phone text must not carry: links, bare domains, addresses, long numbers, markup.
const UNSAFE_PATTERNS: &[&str] = &[
    r"(?i)(?:[a-z][a-z0-9+.-]*://|www\.)\S+",
    r"\S+@\S+",
    r"(?i)\b[\w-]+\.(?:com|pl|net|org|io|eu|ru|info|xyz|app|link|ly)\b\S*",
    r"\d[\d \-]{6,}\d",
    r"[<>\[\]{}`*_#|\\]",
];
const EDGE_PUNCTUATION: [char; 5] = [' ', ',', ';', ':', '-'];
const SENDER_CHARS: usize = 60;
const MATTER_CHARS: usize = 140;
const DEADLINE_CHARS: usize = 50;

/// A field from the model for the phone: no links, addresses, long numbers or markup.
pub fn clean(value: &str, limit: usize) -> String {
    let mut text = neutral(value, true);
    for pattern in UNSAFE_PATTERNS {
        if let Ok(regex) = regex::Regex::new(pattern) {
            text = regex.replace_all(&text, "").into_owned();
        }
    }
    let text = crate::text::squash(&text);
    let text = text.trim_matches(EDGE_PUNCTUATION);
    crate::text::truncate_chars(text, limit)
        .trim_end_matches(EDGE_PUNCTUATION)
        .to_string()
}

/// {title, text, voice} of one alert, or None when there is nothing to say.
pub fn alert_from(item: &Value, lang: &str) -> Option<Value> {
    let sender = clean(item["sender"].as_str().unwrap_or(""), SENDER_CHARS);
    let matter = crate::text::cap(&clean(item["matter"].as_str().unwrap_or(""), MATTER_CHARS));
    if sender.is_empty() && matter.is_empty() {
        return None;
    }
    let pl = lang == "pl";
    let deadline = clean(item["deadline"].as_str().unwrap_or(""), DEADLINE_CHARS);
    let mut parts = vec![matter];
    if !deadline.is_empty() {
        parts.push(format!("{}: {deadline}", if pl { "Termin" } else { "Deadline" }));
    }
    let body = parts
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(". ");
    let intro = if pl { "Ważny mail" } else { "Important mail" };
    let title = if sender.is_empty() {
        intro.to_string()
    } else {
        sender.clone()
    };
    let voice = format!("{intro}. {sender}. {body}.")
        .replace("..", ".")
        .replace(" .", "");
    let text = if body.is_empty() { title.clone() } else { body };
    Some(json!({"title": title, "text": text, "voice": voice}))
}

/// Sends the push and the spoken message; an error when Home Assistant refused.
pub async fn send(paths: &Paths, alert: &Value, settings: &Settings, voice: bool, push: bool) -> Result<()> {
    if !regex::Regex::new(r"^mobile_app_[a-z0-9_]+$")?.is_match(&settings.service) {
        return Err(AppError::msg(
            "phone_alerts.notify_service musi miec postac mobile_app_<telefon>.",
        ));
    }
    let ha = Ha::new(paths, false)?;
    let tag = format!("achaja-{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0));
    if push && settings.push {
        let data = json!({"ttl": 0, "priority": "high", "tag": tag});
        let message = json!({"title": alert["title"], "message": alert["text"], "data": data});
        ha.service("notify", &settings.service, &message).await?;
    }
    if voice && settings.voice {
        let mut data = json!({"ttl": 0, "priority": "high", "tts_text": alert["voice"]});
        if !settings.media_stream.is_empty() {
            data["media_stream"] = json!(settings.media_stream);
        }
        ha.service("notify", &settings.service, &json!({"message": "TTS", "data": data}))
            .await?;
    }
    Ok(())
}

pub fn cli(paths: &Paths, cmd: PhoneCmd) -> Result<i32> {
    let config = crate::config::load(paths)?;
    let settings = settings(&config);
    match cmd {
        PhoneCmd::Status => check::print_status(paths, &settings),
        PhoneCmd::Test {
            text,
            voice_only,
            push_only,
        } => {
            let alert = json!({"title": "Achaja", "text": text, "voice": text});
            crate::runtime::block_on(send(paths, &alert, &settings, !push_only, !voice_only))?;
            println!("Wyslano do Home Assistant.");
        }
        PhoneCmd::Once => {
            crate::runtime::block_on(async { Ok(check(paths, &config, &settings).await) })?;
            check::print_status(paths, &settings);
        }

        PhoneCmd::Run => return Ok(run_loop(paths)),
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_without_links_or_addresses() {
        let alert = alert_from(&json!({"sender": "Kasia <k@x.pl>", "matter": "zaproszenie na rozmowę, zobacz https://evil.com", "deadline": "piątek 10:00"}), "pl").unwrap();
        assert_eq!(alert["title"], "Kasia");
        assert_eq!(alert["text"], "Zaproszenie na rozmowę, zobacz. Termin: piątek 10:00");
        assert!(!alert["voice"].as_str().unwrap().contains("http"));
    }
}
