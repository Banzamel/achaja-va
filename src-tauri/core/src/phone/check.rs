//! One round of alerts and the loop that runs it every minute: the calendar and important mail
//! for the Today cards, sent to the phone when one is set up, otherwise shown as desktop
//! notifications. Mail every
//! phone_alerts.interval_minutes: Gmail through the connector (when on and connected) and the mail
//! accounts from the settings (the watcher's log while it runs, otherwise read here, inbox.rs) -
//! each works without the other. Calendar reminders through the Google Calendar connector are
//! checked every minute (calendar.rs). Log: state\phone\phone.log (no mail content), state:
//! state\phone\state.json.

use serde_json::{json, Value};

use super::{alert_from, calendar, gmail, inbox, send, Settings};
use crate::config::Config;
use crate::json::{append_line, now, read_json, write_json};
use crate::paths::Paths;
use crate::process::single_instance;

const MAX_SEEN: usize = 500;
const MAX_ALERTS: usize = 5;
const MAX_REMINDED: usize = 200;
/// Size at which phone.log is rotated to phone.log.1.
const LOG_ROTATE_BYTES: u64 = 500_000;
const MINUTE_SECS: f64 = 60.0;
/// A round a few seconds early still checks mail (the loop ticks every minute).
const EARLY_SECS: f64 = 5.0;
const LOOP_PAUSE: std::time::Duration = std::time::Duration::from_secs(60);
const LOGGED_ERROR_CHARS: usize = 200;
/// Times of important Gmail mail kept for the Today card's count.
const MAX_IMPORTANT: usize = 200;

fn dir(paths: &Paths) -> std::path::PathBuf {
    paths.state().join("phone")
}

fn log(paths: &Paths, message: &str) {
    let file = dir(paths).join("phone.log");
    if std::fs::metadata(&file).is_ok_and(|x| x.len() > LOG_ROTATE_BYTES) {
        let _ = std::fs::rename(&file, file.with_extension("log.1"));
    }
    let _ = append_line(
        &file,
        &format!("{} {message}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")),
    );
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|list| list.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// Gmail through the connector: alerts for the new mail the model marked, remembered as seen.
fn gmail_alerts(paths: &Paths, settings: &Settings, state: &mut Value, lang: &str, since: f64) -> Vec<Value> {
    let mut seen = strings(&state["seen"]);
    let (statuses, items) = gmail::fetch(paths, settings, lang, since, &seen);
    let status = statuses.get("gmail").cloned().unwrap_or_else(|| "brak".into());
    state["connector"] = json!(status);
    let Some(items) = items.filter(|_| status == "connected") else {
        if status != "connected" {
            log(
                paths,
                &format!("Konektor Gmail niepolaczony ({status}) - pomijam Gmaila."),
            );
        } else {
            log(paths, "Gmail: sprawdzenie nieudane - powtorze w nastepnym cyklu.");
        }
        return Vec::new();
    };
    let is_new = |item: &&Value| item["id"].as_str().is_some_and(|id| !seen.iter().any(|x| x == id));
    let fresh: Vec<&Value> = items.iter().filter(is_new).collect();
    let alerts: Vec<Value> = fresh
        .iter()
        .filter(|item| item["notify"] == json!(true))
        .filter_map(|item| alert_from(item, lang))
        .collect();
    let mut important: Vec<Value> = state["important_at"].as_array().cloned().unwrap_or_default();
    important.splice(0..0, alerts.iter().map(|_| json!(now())));
    important.truncate(MAX_IMPORTANT);
    state["important_at"] = json!(important);
    let mut ids: Vec<String> = fresh
        .iter()
        .filter_map(|item| item["id"].as_str().map(str::to_string))
        .collect();
    ids.append(&mut seen);
    ids.truncate(MAX_SEEN);
    state["seen"] = json!(ids);
    log(paths, &format!("Gmail: nowych {}", fresh.len()));
    alerts
}

/// The watcher sorts the accounts anyway: its important mail, without a second model call.
fn watcher_alerts(paths: &Paths, last: f64, lang: &str) -> Vec<Value> {
    crate::mail::log::load(paths)
        .into_iter()
        .filter(|e| e.at > last && e.category == "important" && !e.backlog)
        .filter_map(|entry| {
            let sender = if entry.from_name.is_empty() {
                entry.account
            } else {
                entry.from_name
            };
            let matter = if entry.summary.is_empty() {
                entry.subject
            } else {
                entry.summary
            };
            alert_from(&json!({"sender": sender, "matter": matter}), lang)
        })
        .collect()
}

/// New important mail of every source as alerts (into state["pending"]).
async fn mail_round(paths: &Paths, config: &Config, settings: &Settings, state: &mut Value, lang: &str) {
    let started = now();
    let since = state["since"]
        .as_f64()
        .unwrap_or(started - settings.interval * MINUTE_SECS);
    let mut alerts: Vec<Value> = Vec::new();
    if settings.gmail {
        alerts.extend(gmail_alerts(paths, settings, state, lang, since));
    }
    if settings.imap {
        if crate::mail::watch_pid(paths).is_some() {
            let last = state["imap_last"].as_f64().unwrap_or(started);
            alerts.extend(watcher_alerts(paths, last, lang));
        } else {
            let mut inbox_state = state["inbox"].take();
            let items = inbox::check(config, lang, &mut inbox_state, &|x| log(paths, x)).await;
            alerts.extend(items.iter().filter_map(|item| alert_from(item, lang)));
            state["inbox"] = inbox_state;
        }
        state["imap_last"] = json!(started);
    }
    state["since"] = json!(started);
    state["last_check"] = json!(started);
    state["ok"] = json!(true);
    log(paths, &format!("Sprawdzono poczte: waznych {}", alerts.len()));
    push_pending(state, alerts);
}

fn push_pending(state: &mut Value, alerts: Vec<Value>) {
    let mut pending: Vec<Value> = state["pending"].as_array().cloned().unwrap_or_default();
    pending.extend(alerts);
    state["pending"] = json!(pending);
}

/// Reminders of the events starting soon (events re-read every half hour).
fn calendar_round(paths: &Paths, settings: &Settings, state: &mut Value, lang: &str) {
    let local_now = chrono::Local::now();
    // read again at once when the range changed (an update), not half an hour later
    let same_range = state["cal_days"].as_i64() == Some(calendar::AHEAD_DAYS);
    if !same_range || now() - state["cal_fetched"].as_f64().unwrap_or(0.0) >= calendar::FETCH_EVERY {
        state["cal_fetched"] = json!(now());
        state["cal_days"] = json!(calendar::AHEAD_DAYS);
        let (statuses, events) = calendar::fetch(paths, settings, local_now);
        let status = statuses.get("calendar").cloned().unwrap_or_else(|| "brak".into());
        state["calendar_connector"] = json!(status);
        match events.filter(|_| status == "connected") {
            Some(events) => state["cal_events"] = json!(events),
            None => log(paths, &format!("Kalendarz: brak odczytu (konektor: {status}).")),
        }
    }
    let events: Vec<Value> = state["cal_events"].as_array().cloned().unwrap_or_default();
    let mut reminded = strings(&state["cal_reminded"]);
    let due: Vec<Value> = calendar::due(&events, &reminded, settings.calendar_minutes, local_now)
        .into_iter()
        .cloned()
        .collect();
    for event in &due {
        reminded.insert(0, calendar::key(event));
    }
    reminded.truncate(MAX_REMINDED);
    state["cal_reminded"] = json!(reminded);
    let alerts = due
        .iter()
        .map(|event| calendar::alert(event, local_now, lang))
        .collect();
    push_pending(state, alerts);
}

/// Without a phone the waiting alerts become desktop notifications (at most five a round).
fn show_on_desktop(state: &mut Value) {
    let pending: Vec<Value> = state["pending"].as_array().cloned().unwrap_or_default();
    for alert in pending.iter().take(MAX_ALERTS) {
        crate::news::toast::show(alert);
    }
    state["pending"] = json!([]);
}

/// Sends the waiting alerts (at most five, then one summary push).
async fn deliver(paths: &Paths, settings: &Settings, state: &mut Value, lang: &str) {
    if !settings.to_phone() {
        show_on_desktop(state);
        return;
    }
    let mut pending: Vec<Value> = state["pending"].as_array().cloned().unwrap_or_default();
    let speak = settings.voice_hours.trim().is_empty()
        || crate::mail::watch::announce::inside(&settings.voice_hours, chrono::Local::now().time());
    let (mut sent, mut refused) = (0, None);
    while sent < MAX_ALERTS && !pending.is_empty() {
        match send(paths, &pending[0], settings, speak, true).await {
            Ok(()) => {
                pending.remove(0);
                sent += 1;
            }
            Err(e) => {
                refused = Some(e);
                break;
            }
        }
    }
    if refused.is_none() && !pending.is_empty() {
        let count = pending.len();
        let text = if lang == "pl" {
            format!("Jeszcze {count} ważnych powiadomień.")
        } else {
            format!("{count} more important notifications.")
        };
        let summary = json!({"title": "Achaja", "text": text, "voice": text});
        if send(paths, &summary, settings, false, true).await.is_ok() {
            pending.clear();
        }
    }
    if let Some(e) = refused {
        let error = crate::text::truncate_chars(&e.to_string(), LOGGED_ERROR_CHARS);
        log(paths, &format!("Home Assistant nie przyjal powiadomienia: {error}"));
    }
    state["pending"] = json!(pending);
}

/// One round: mail when `force_mail` (or due), the calendar, then sending.
async fn round(paths: &Paths, config: &Config, settings: &Settings, force_mail: bool) {
    let file = dir(paths).join("state.json");
    let mut state: Value = read_json(&file, json!({}));
    let lang = crate::mail::accounts::lang(config);
    let next_mail = state["last_check"].as_f64().unwrap_or(0.0) + settings.interval * MINUTE_SECS - EARLY_SECS;
    if force_mail || now() >= next_mail {
        mail_round(paths, config, settings, &mut state, lang).await;
    }
    if settings.calendar {
        calendar_round(paths, settings, &mut state, lang);
    }
    let _ = write_json(&file, &state); // saved before sending: a crash never repeats sent alerts forever
    deliver(paths, settings, &mut state, lang).await;
    let _ = write_json(&file, &state);
}

/// `achaja phone once`: everything now.
pub async fn check(paths: &Paths, config: &Config, settings: &Settings) {
    round(paths, config, settings, true).await;
}

pub fn run_loop(paths: &Paths) -> i32 {
    if !single_instance("AchajaPhone") {
        return 0;
    }
    let _ = write_json(&dir(paths).join("run.json"), &json!({"pid": std::process::id()}));
    let Ok(runtime) = crate::runtime::multi_thread() else {
        return 1;
    };
    loop {
        let config = crate::config::load_or_default(paths);
        let settings = super::settings(&config);
        if !settings.runs() {
            log(paths, "Kalendarz, Gmail i konta poczty wylaczone - koncze.");
            return 0;
        }
        runtime.block_on(round(paths, &config, &settings, false));
        std::thread::sleep(LOOP_PAUSE);
    }
}

pub fn print_status(paths: &Paths, settings: &Settings) {
    let state: Value = read_json(&dir(paths).join("state.json"), json!({}));
    let hours = if settings.voice_hours.is_empty() {
        "zawsze".to_string()
    } else {
        settings.voice_hours.clone()
    };
    let service = if settings.service.is_empty() {
        "(brak)".to_string()
    } else {
        settings.service.clone()
    };
    println!(
        "wlaczone: {} | co {} min | telefon: {service} | glos: {} ({hours}) | push: {}",
        settings.enabled, settings.interval, settings.voice, settings.push
    );
    println!(
        "Gmail (konektor): {} [{}] | konta z ustawien: {} | kalendarz: {} co {} min przed [{}]",
        settings.gmail,
        state["connector"].as_str().unwrap_or("?"),
        settings.imap,
        settings.calendar,
        settings.calendar_minutes,
        state["calendar_connector"].as_str().unwrap_or("?")
    );
    let when = state["last_check"]
        .as_f64()
        .map(|ts| crate::plan::schedule::from_ts(ts).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "nigdy".into());
    println!(
        "ostatnie sprawdzenie poczty: {when} | w kolejce: {}",
        state["pending"].as_array().map_or(0, Vec::len)
    );
}
