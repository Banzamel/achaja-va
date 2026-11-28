//! One round of work news and the loop that runs it every minute: Jira every news.jira_minutes,
//! Slack every news.slack_minutes, each only while its connector is connected. Remembered ids
//! keep a message from being reported twice. Log: state\news\news.log (no message content),
//! state: state\news\state.json.

use serde_json::{json, Value};

use super::{alert, deliver, jira, slack, Settings};
use crate::config::Config;
use crate::json::{append_line, now, read_json, write_json};
use crate::paths::Paths;
use crate::process::single_instance;

pub const OVERLAP: f64 = 300.0;
const MAX_SEEN: usize = 500;

fn dir(paths: &Paths) -> std::path::PathBuf {
    paths.state().join("news")
}

pub fn state(paths: &Paths) -> Value {
    read_json(&dir(paths).join("state.json"), json!({}))
}

fn log(paths: &Paths, msg: &str) {
    let file = dir(paths).join("news.log");
    if std::fs::metadata(&file).map(|m| m.len() > 500_000).unwrap_or(false) {
        let _ = std::fs::rename(&file, file.with_extension("log.1"));
    }
    let _ = append_line(&file, &format!("{} {msg}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")));
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// The new items (not seen before) and the updated seen list.
pub fn fresh(items: &[Value], seen: &[String], id: impl Fn(&Value) -> String) -> (Vec<Value>, Vec<String>) {
    let new: Vec<Value> = items.iter().filter(|i| { let k = id(i); !k.is_empty() && !seen.contains(&k) }).cloned().collect();
    let mut ids: Vec<String> = new.iter().map(&id).collect();
    ids.extend(seen.iter().cloned());
    ids.truncate(MAX_SEEN);
    (new, ids)
}

fn due(st: &Value, key: &str, every: f64, force: bool) -> bool {
    force || now() >= st[key]["last"].as_f64().unwrap_or(0.0) + every - 5.0
}

/// False when Claude Code said lately that the connector is not connected: no model call then
/// (the Integrations page or a run after half an hour asks again).
fn worth_asking(paths: &Paths, key: &str) -> bool {
    let inv = crate::connectors::inventory::load(paths);
    now() - inv.at > 1800.0 || inv.status(key) == Some("connected")
}

fn jira_round(paths: &Paths, s: &Settings, st: &mut Value, lang: &str) -> Vec<Value> {
    let started = now();
    if !worth_asking(paths, "atlassian") {
        st["jira"]["last"] = json!(started);
        return Vec::new();
    }
    let since = st["jira"]["since"].as_f64().unwrap_or(started - s.jira_every);
    let cloud = st["jira"]["cloud_id"].as_str().unwrap_or("").to_string();
    let (statuses, cloud, items) = jira::fetch(paths, s, lang, since, &cloud);
    let status = statuses.get("atlassian").cloned().unwrap_or_else(|| "brak".into());
    st["jira"]["status"] = json!(status);
    st["jira"]["last"] = json!(started);
    let Some(items) = items.filter(|_| status == "connected") else {
        log(paths, &format!("Jira: bez odczytu (konektor: {status})."));
        return Vec::new();
    };
    let (new, seen) = fresh(&items, &strings(&st["jira"]["seen"]), jira::id);
    st["jira"] = json!({"since": started, "last": started, "status": status, "cloud_id": cloud, "seen": seen});
    log(paths, &format!("Jira: zmienionych {}, nowych {}", items.len(), new.len()));
    new.iter().filter(|i| i["notify"] == json!(true)).filter_map(|i| alert::from_jira(i, lang)).collect()
}

fn slack_round(paths: &Paths, s: &Settings, st: &mut Value, lang: &str) -> Vec<Value> {
    let started = now();
    if !worth_asking(paths, "slack") {
        st["slack"]["last"] = json!(started);
        return Vec::new();
    }
    let since = st["slack"]["since"].as_f64().unwrap_or(started - s.slack_every);
    let seen = strings(&st["slack"]["seen"]);
    let (statuses, items) = slack::fetch(paths, s, lang, since, &seen);
    let status = statuses.get("slack").cloned().unwrap_or_else(|| "brak".into());
    st["slack"]["status"] = json!(status);
    st["slack"]["last"] = json!(started);
    let Some(items) = items.filter(|_| status == "connected") else {
        log(paths, &format!("Slack: bez odczytu (konektor: {status})."));
        return Vec::new();
    };
    let id = |i: &Value| i["id"].as_str().unwrap_or("").to_string();
    let (new, seen) = fresh(&items, &seen, id);
    st["slack"] = json!({"since": started, "last": started, "status": status, "seen": seen});
    log(paths, &format!("Slack: wiadomosci {}, nowych {}", items.len(), new.len()));
    new.iter().filter(|i| i["notify"] == json!(true)).filter_map(|i| alert::from_slack(i, lang)).collect()
}

/// Every source that is due (all of them when `force`), then delivery.
pub async fn round(paths: &Paths, cfg: &Config, force: bool) {
    let s = super::settings(cfg);
    let lang = crate::mail::accounts::lang(cfg);
    let mut st = state(paths);
    let mut alerts = Vec::new();
    if s.jira && due(&st, "jira", s.jira_every, force) {
        alerts.extend(jira_round(paths, &s, &mut st, lang));
    }
    if s.slack && due(&st, "slack", s.slack_every, force) {
        alerts.extend(slack_round(paths, &s, &mut st, lang));
    }
    deliver::remember(&mut st, &alerts);
    st["last_check"] = json!(now());
    let _ = write_json(&dir(paths).join("state.json"), &st); // before delivering: a crash never repeats news
    deliver::deliver(paths, cfg, &s, alerts, lang, &|m| log(paths, m)).await;
}

pub fn run_loop(paths: &Paths) -> i32 {
    if !single_instance("AchajaNews") {
        return 0;
    }
    let _ = write_json(&dir(paths).join("run.json"), &json!({"pid": std::process::id()}));
    let Ok(rt) = crate::runtime::multi_thread() else { return 1 };
    loop {
        let cfg = crate::config::load_or_default(paths);
        if !super::settings(&cfg).enabled {
            log(paths, "news wylaczone - koncze.");
            return 0;
        }
        rt.block_on(round(paths, &cfg, false));
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}

pub fn print_status(paths: &Paths) {
    let cfg = crate::config::load_or_default(paths);
    let s = super::settings(&cfg);
    let st = state(paths);
    let when = |k: &str| st[k]["last"].as_f64().map(|t| crate::plan::schedule::from_ts(t).format("%H:%M").to_string()).unwrap_or_else(|| "nigdy".into());
    println!("wlaczone: {} | glos: {} ({}) | telefon: {}", s.enabled, s.voice, s.voice_hours, s.phone);
    println!("Jira: {} co {} min [{}] ostatnio {}", s.jira, s.jira_every / 60.0, st["jira"]["status"].as_str().unwrap_or("?"), when("jira"));
    println!("Slack: {} co {} min [{}] ostatnio {} | DM: {} | wzmianki: {} | kanaly: {}", s.slack, s.slack_every / 60.0, st["slack"]["status"].as_str().unwrap_or("?"), when("slack"), s.slack_dm, s.slack_mentions, s.channels.join(", "));
    for a in st["recent"].as_array().cloned().unwrap_or_default().iter().take(5) {
        println!("- {} | {}", a["title"].as_str().unwrap_or(""), a["text"].as_str().unwrap_or(""));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unseen_items_and_a_bounded_memory() {
        let items = vec![json!({"id": "a"}), json!({"id": "b"}), json!({"id": ""})];
        let (new, seen) = fresh(&items, &["a".to_string()], |i| i["id"].as_str().unwrap_or("").to_string());
        assert_eq!(new.len(), 1);
        assert_eq!(seen, vec!["b", "a"]);
        assert!(due(&json!({}), "jira", 900.0, false));
        assert!(!due(&json!({"jira": {"last": now()}}), "jira", 900.0, false));
    }
}
