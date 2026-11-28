//! Where news goes. Always: a note in the conversation and a desktop notification. When the user
//! wants it: said aloud here (inside news.voice_hours and never while they talk to Achaja - then
//! the note is enough) and pushed to the phone through Home Assistant (when phone alerts are set
//! up). At most five at once; the rest is one summary.

use serde_json::{json, Value};

use super::Settings;
use crate::config::Config;
use crate::paths::Paths;

const MAX_AT_ONCE: usize = 5;

/// The last news for the Today panel (newest first).
pub fn remember(st: &mut Value, alerts: &[Value]) {
    let mut recent: Vec<Value> = st["recent"].as_array().cloned().unwrap_or_default();
    for a in alerts {
        let mut a = a.clone();
        a["at"] = json!(crate::json::now());
        recent.insert(0, a);
    }
    recent.truncate(10);
    st["recent"] = json!(recent);
}

fn summary(n: usize, lang: &str) -> Value {
    let text = if lang == "pl" {
        format!("Jeszcze {n} nowości z pracy.")
    } else {
        format!("{n} more work updates.")
    };
    json!({"source": "news", "title": "Achaja", "text": text, "voice": text})
}

pub async fn deliver(paths: &Paths, cfg: &Config, s: &Settings, alerts: Vec<Value>, lang: &str, log: &dyn Fn(&str)) {
    if alerts.is_empty() {
        return;
    }
    let mut list: Vec<Value> = alerts.iter().take(MAX_AT_ONCE).cloned().collect();
    if alerts.len() > MAX_AT_ONCE {
        list.push(summary(alerts.len() - MAX_AT_ONCE, lang));
    }
    for a in &alerts {
        let note = format!(
            "{} — {}",
            a["title"].as_str().unwrap_or(""),
            a["text"].as_str().unwrap_or("")
        );
        crate::chat::append(paths, "note", &note);
    }
    for a in &list {
        super::toast::show(a);
    }
    let speak_now = s.voice
        && (s.voice_hours.trim().is_empty()
            || crate::mail::watch::announce::inside(&s.voice_hours, chrono::Local::now().time()))
        && !crate::state::user_busy(paths);
    if speak_now {
        let text = list
            .iter()
            .filter_map(|a| a["voice"].as_str())
            .collect::<Vec<_>>()
            .join(" ");
        crate::state::set_last_voice(paths, &text);
        crate::voice::speak::say(paths, &text);
    }
    let phone = crate::phone::settings(cfg);
    if s.phone && phone.enabled && !phone.service.is_empty() {
        let phone_voice = phone.voice_hours.trim().is_empty()
            || crate::mail::watch::announce::inside(&phone.voice_hours, chrono::Local::now().time());
        for a in &list {
            if let Err(e) = crate::phone::send(paths, a, &phone, phone_voice, true).await {
                log(&format!(
                    "Home Assistant nie przyjal powiadomienia: {}",
                    crate::text::truncate_chars(&e.to_string(), 200)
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
        let mut st = json!({});
        let many: Vec<Value> = (0..12).map(|i| json!({"title": format!("t{i}")})).collect();
        remember(&mut st, &many);
        let r = st["recent"].as_array().unwrap();
        assert_eq!(r.len(), 10);
        assert_eq!(r[0]["title"], "t11");
        assert_eq!(summary(3, "pl")["text"], "Jeszcze 3 nowości z pracy.");
    }
}
