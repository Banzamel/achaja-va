//! Where news goes. Always: a line in the conversation; a desktop notification while Achaja's
//! window is not on the screen (notice.rs). When the user wants it: said aloud, only while the
//! window is on the screen (inside news.voice_hours and never while they talk to Achaja - then
//! the line is enough), and pushed to the phone through Home Assistant (when phone alerts are set
//! up). At most five at once; the rest is one summary.

use serde_json::{json, Value};

use super::Settings;
use crate::config::Config;
use crate::paths::Paths;

const MAX_AT_ONCE: usize = 5;
/// How many past items the Today panel can look back on.
/// Kept on disk for the Slack card and the details (the model is never asked for them again).
const RECENT_KEPT: usize = 30;

/// The last news for the Today panel (newest first).
pub fn remember(state: &mut Value, alerts: &[Value]) {
    let mut recent: Vec<Value> = state["recent"].as_array().cloned().unwrap_or_default();
    for alert in alerts {
        let mut alert = alert.clone();
        alert["at"] = json!(crate::json::now());
        recent.insert(0, alert);
    }
    recent.truncate(RECENT_KEPT);
    state["recent"] = json!(recent);
}

fn summary(count: usize, lang: &str) -> Value {
    let text = if lang == "pl" {
        format!("Jeszcze {count} nowości z pracy.")
    } else {
        format!("{count} more work updates.")
    };
    json!({"source": "news", "title": "Achaja", "text": text, "voice": text})
}

pub async fn deliver(
    paths: &Paths,
    config: &Config,
    settings: &Settings,
    alerts: Vec<Value>,
    lang: &str,
    log: &dyn Fn(&str),
) {
    if alerts.is_empty() {
        return;
    }
    let mut list: Vec<Value> = alerts.iter().take(MAX_AT_ONCE).cloned().collect();
    if alerts.len() > MAX_AT_ONCE {
        list.push(summary(alerts.len() - MAX_AT_ONCE, lang));
    }
    for alert in &alerts {
        crate::notice::note(paths, alert);
    }
    for alert in &list {
        crate::notice::push(paths, alert);
    }
    // away from the window nothing is read aloud: the notifications say it
    let speak_now = settings.voice
        && crate::notice::window_on_screen(paths)
        && (settings.voice_hours.trim().is_empty()
            || crate::mail::watch::announce::inside(&settings.voice_hours, chrono::Local::now().time()))
        && !crate::state::user_busy(paths);
    if speak_now {
        let text = list
            .iter()
            .filter_map(|alert| alert["voice"].as_str())
            .collect::<Vec<_>>()
            .join(" ");
        crate::state::set_last_voice(paths, &text);
        crate::voice::speak::say(paths, &text);
    }
    let phone = crate::phone::settings(config);
    if settings.phone && phone.enabled && !phone.service.is_empty() {
        let phone_voice = phone.voice_hours.trim().is_empty()
            || crate::mail::watch::announce::inside(&phone.voice_hours, chrono::Local::now().time());
        for alert in &list {
            if let Err(error) = crate::phone::send(paths, alert, &phone, phone_voice, true).await {
                log(&format!(
                    "Home Assistant nie przyjal powiadomienia: {}",
                    crate::text::truncate_chars(&error.to_string(), 200)
                ));
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_ten_newest() {
        let mut state = json!({});
        let many: Vec<Value> = (0..32).map(|i| json!({"title": format!("t{i}")})).collect();
        remember(&mut state, &many);
        let recent = state["recent"].as_array().unwrap();
        assert_eq!(recent.len(), RECENT_KEPT);
        assert_eq!(recent[0]["title"], "t31");
        assert_eq!(summary(3, "pl")["text"], "Jeszcze 3 nowości z pracy.");
    }
}
