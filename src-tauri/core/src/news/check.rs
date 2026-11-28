//! The rounds of work news and the loop that runs them every minute: Jira every
//! news.jira_minutes, Slack every news.slack_minutes, only in working hours (news.work_hours,
//! news.work_days_only) and only while a connector is connected. When one source is due and the
//! other is at least half-way there, both go in one run (rounds.rs). Remembered ids keep a message
//! from being reported twice. Log: state\news\news.log (no content), state: state\news\state.json.

use chrono::Datelike;
use serde_json::{json, Value};

use super::{deliver, rounds, Settings};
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

pub fn log(paths: &Paths, msg: &str) {
    let file = dir(paths).join("news.log");
    if std::fs::metadata(&file).map(|m| m.len() > 500_000).unwrap_or(false) {
        let _ = std::fs::rename(&file, file.with_extension("log.1"));
    }
    let _ = append_line(
        &file,
        &format!("{} {msg}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")),
    );
}

pub fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// The new items (not seen before) and the updated seen list.
pub fn fresh(items: &[Value], seen: &[String], id: impl Fn(&Value) -> String) -> (Vec<Value>, Vec<String>) {
    let new: Vec<Value> = items
        .iter()
        .filter(|i| {
            let k = id(i);
            !k.is_empty() && !seen.contains(&k)
        })
        .cloned()
        .collect();
    let mut ids: Vec<String> = new.iter().map(&id).collect();
    ids.extend(seen.iter().cloned());
    ids.truncate(MAX_SEEN);
    (new, ids)
}

/// How far (0 = just checked, 1 = due) a source is towards its next check.
fn progress(st: &Value, key: &str, every: f64, at: f64) -> f64 {
    (at - st[key]["last"].as_f64().unwrap_or(0.0) + 5.0) / every
}

/// Inside the working hours (empty = always) and, with work_days_only, Monday to Friday.
pub fn working(s: &Settings, at: chrono::DateTime<chrono::Local>) -> bool {
    let day_ok = !s.work_days_only || at.weekday().number_from_monday() <= 5;
    let hours_ok = s.work_hours.trim().is_empty() || crate::mail::watch::announce::inside(&s.work_hours, at.time());
    day_ok && hours_ok
}

/// (check Jira, check Slack) now; `force` checks both whatever the time.
pub fn plan(s: &Settings, st: &Value, at: f64, force: bool, jira_ok: bool, slack_ok: bool) -> (bool, bool) {
    let jira = s.jira && jira_ok;
    let slack = s.slack && slack_ok;
    if force {
        return (jira, slack);
    }
    let (pj, ps) = (
        progress(st, "jira", s.jira_every, at),
        progress(st, "slack", s.slack_every, at),
    );
    let (dj, ds) = (jira && pj >= 1.0, slack && ps >= 1.0);
    // piggyback: one run is cheaper than two shortly after each other
    (dj || (ds && jira && pj >= 0.5), ds || (dj && slack && ps >= 0.5))
}

/// Every source that is due (all of them when `force`), then delivery.
pub async fn round(paths: &Paths, cfg: &Config, force: bool) {
    let s = super::settings(cfg);
    if !force && !working(&s, chrono::Local::now()) {
        return;
    }
    let lang = crate::mail::accounts::lang(cfg);
    let mut st = state(paths);
    let started = now();
    let (jira_ok, slack_ok) = (
        rounds::worth_asking(paths, "atlassian"),
        rounds::worth_asking(paths, "slack") && !super::slack::wanted(&s).is_empty(),
    );
    let (do_jira, do_slack) = plan(&s, &st, started, force, jira_ok, slack_ok);
    let alerts = match (do_jira, do_slack) {
        (true, true) => rounds::together(paths, &s, &mut st, lang),
        (true, false) => rounds::jira_only(paths, &s, &mut st, lang),
        (false, true) => rounds::slack_only(paths, &s, &mut st, lang),
        (false, false) => return,
    };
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
    let Ok(rt) = crate::runtime::multi_thread() else {
        return 1;
    };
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
    let when = |k: &str| {
        st[k]["last"]
            .as_f64()
            .map(|t| crate::plan::schedule::from_ts(t).format("%H:%M").to_string())
            .unwrap_or_else(|| "nigdy".into())
    };
    let hours = if s.work_hours.is_empty() {
        "zawsze".to_string()
    } else {
        s.work_hours.clone()
    };
    println!(
        "wlaczone: {} | godziny pracy: {hours}{} | glos: {} ({}) | telefon: {}",
        s.enabled,
        if s.work_days_only { " pon-pt" } else { "" },
        s.voice,
        s.voice_hours,
        s.phone
    );
    println!(
        "Jira: {} co {} min [{}] ostatnio {}",
        s.jira,
        s.jira_every / 60.0,
        st["jira"]["status"].as_str().unwrap_or("?"),
        when("jira")
    );
    println!(
        "Slack: {} co {} min [{}] ostatnio {} | DM: {} | wzmianki: {} | kanaly: {}",
        s.slack,
        s.slack_every / 60.0,
        st["slack"]["status"].as_str().unwrap_or("?"),
        when("slack"),
        s.slack_dm,
        s.slack_mentions,
        s.channels.join(", ")
    );
    for a in st["recent"].as_array().cloned().unwrap_or_default().iter().take(5) {
        println!(
            "- {} | {}",
            a["title"].as_str().unwrap_or(""),
            a["text"].as_str().unwrap_or("")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn settings() -> Settings {
        super::super::settings(&Config::new(
            json!({"news": {"jira_minutes": 20, "slack_minutes": 10, "work_hours": "08:00-18:00", "work_days_only": true}}),
        ))
    }

    #[test]
    fn only_unseen_items_and_a_bounded_memory() {
        let items = vec![json!({"id": "a"}), json!({"id": "b"}), json!({"id": ""})];
        let (new, seen) = fresh(&items, &["a".to_string()], |i| {
            i["id"].as_str().unwrap_or("").to_string()
        });
        assert_eq!(new.len(), 1);
        assert_eq!(seen, vec!["b", "a"]);
    }

    #[test]
    fn one_run_when_the_other_is_half_way() {
        let s = settings();
        let t = 100_000.0;
        // Slack due, Jira checked 12 of 20 minutes ago: both together
        let st = json!({"jira": {"last": t - 720.0}, "slack": {"last": t - 600.0}});
        assert_eq!(plan(&s, &st, t, false, true, true), (true, true));
        // Jira checked 5 minutes ago: Slack alone
        let st = json!({"jira": {"last": t - 300.0}, "slack": {"last": t - 600.0}});
        assert_eq!(plan(&s, &st, t, false, true, true), (false, true));
        // a disconnected connector is never asked
        assert_eq!(plan(&s, &json!({}), t, true, false, true), (false, true));
    }

    #[test]
    fn working_hours_and_days() {
        let s = settings();
        let at = |d, h| {
            chrono::Local
                .with_ymd_and_hms(2026, 11, d, h, 0, 0)
                .single()
                .expect("valid date")
        };
        assert!(working(&s, at(27, 9))); // Friday 9:00
        assert!(!working(&s, at(27, 19)));
        assert!(!working(&s, at(28, 9))); // Saturday
    }
}
