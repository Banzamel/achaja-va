//! `achaja phone status`: the settings and the last state of the background checks (calendar,
//! important mail, phone alerts) in one look.

use serde_json::{json, Value};

use super::Settings;
use crate::json::read_json;
use crate::paths::Paths;

pub fn print_status(paths: &Paths, settings: &Settings) {
    let state: Value = read_json(&paths.state().join("phone").join("state.json"), json!({}));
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
