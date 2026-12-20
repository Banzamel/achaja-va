//! The rounds of work news and the loop that runs them every minute: Jira every
//! news.jira_minutes, Slack every news.slack_minutes, only in working hours (news.work_hours,
//! news.work_days_only) and only while a connector is connected. When one source is due and the
//! other is at least half-way there, both go in one run (rounds.rs). Remembered ids keep a message
//! from being reported twice. Log: state\news\news.log (no content), state: state\news\state.json.

use chrono::Datelike;
use serde_json::{json, Value};

use super::{deliver, dossier, progress, rounds, Settings};
use crate::config::Config;
use crate::json::{append_line, now, read_json, write_json};
use crate::paths::Paths;
use crate::process::single_instance;

pub const OVERLAP: f64 = 300.0;
const MAX_SEEN: usize = 500;
/// The log is rotated past this size; it only notes what was checked, never content.
const MAX_LOG_BYTES: u64 = 500_000;
/// A minute-loop tick can land a few seconds early; this keeps a due source from waiting a whole extra minute.
const TICK_SLACK_SECS: f64 = 5.0;
/// How far towards its own check the other source must be to ride along in the same run.
const PIGGYBACK_AT: f64 = 0.5;
const LOOP_EVERY: std::time::Duration = std::time::Duration::from_secs(60);
/// Between two steps of filling the knowledge base.
const NEXT_STEP_AFTER: std::time::Duration = std::time::Duration::from_secs(2);
const RECENT_SHOWN: usize = 5;

fn dir(paths: &Paths) -> std::path::PathBuf {
    paths.state().join("news")
}

pub fn state(paths: &Paths) -> Value {
    read_json(&dir(paths).join("state.json"), json!({}))
}

pub fn log(paths: &Paths, message: &str) {
    let file = dir(paths).join("news.log");
    if std::fs::metadata(&file)
        .map(|meta| meta.len() > MAX_LOG_BYTES)
        .unwrap_or(false)
    {
        let _ = std::fs::rename(&file, file.with_extension("log.1"));
    }
    let _ = append_line(
        &file,
        &format!("{} {message}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")),
    );
}

pub fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|list| list.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// The new items (not seen before) and the updated seen list.
pub fn fresh(items: &[Value], seen: &[String], id: impl Fn(&Value) -> String) -> (Vec<Value>, Vec<String>) {
    let new: Vec<Value> = items
        .iter()
        .filter(|i| {
            let key = id(i);
            !key.is_empty() && !seen.contains(&key)
        })
        .cloned()
        .collect();
    let mut ids: Vec<String> = new.iter().map(&id).collect();
    ids.extend(seen.iter().cloned());
    ids.truncate(MAX_SEEN);
    (new, ids)
}

/// How far (0 = just checked, 1 = due) a source is towards its next check.
fn progress(state: &Value, key: &str, every: f64, at: f64) -> f64 {
    (at - state[key]["last"].as_f64().unwrap_or(0.0) + TICK_SLACK_SECS) / every
}

/// Inside the working hours (empty = always) and, with work_days_only, Monday to Friday.
pub fn working(settings: &Settings, at: chrono::DateTime<chrono::Local>) -> bool {
    let day_ok = !settings.work_days_only || at.weekday().number_from_monday() <= 5;
    let hours_ok =
        settings.work_hours.trim().is_empty() || crate::mail::watch::announce::inside(&settings.work_hours, at.time());
    day_ok && hours_ok
}

/// (check Jira, check Slack) now; `force` checks both whatever the time.
pub fn plan(settings: &Settings, state: &Value, at: f64, force: bool, jira_ok: bool, slack_ok: bool) -> (bool, bool) {
    let jira = settings.jira && jira_ok;
    let slack = settings.slack && slack_ok;
    if force {
        return (jira, slack);
    }
    let (jira_progress, slack_progress) = (
        progress(state, "jira", settings.jira_every, at),
        progress(state, "slack", settings.slack_every, at),
    );
    let (jira_due, slack_due) = (jira && jira_progress >= 1.0, slack && slack_progress >= 1.0);
    // piggyback: one run is cheaper than two shortly after each other
    (
        jira_due || (slack_due && jira_rides(settings, jira, jira_progress)),
        slack_due || (jira_due && slack && slack_progress >= PIGGYBACK_AT),
    )
}

/// Jira rides along on a Slack check only when Slack is not live (live Slack runs every minute).
fn jira_rides(settings: &Settings, jira: bool, progress: f64) -> bool {
    !settings.slack_live && jira && progress >= PIGGYBACK_AT
}

/// Every source that is due (all of them when `force` or asked from the window), then delivery.
pub async fn round(paths: &Paths, config: &Config, force: bool) {
    let settings = super::settings(config);
    // "Check now" in the window: everything that is on, at once, also outside working hours
    let asked =
        crate::state::at(paths, crate::state::NEWS_REFRESH) > state(paths)["last_check"].as_f64().unwrap_or(0.0);
    let force = force || asked;
    if !force && !working(&settings, chrono::Local::now()) {
        return;
    }
    let lang = crate::mail::accounts::lang(config);
    let mut state = state(paths);
    let started = now();
    let (jira_ok, slack_ok) = (
        rounds::worth_asking(paths, "atlassian"),
        rounds::worth_asking(paths, "slack") && !super::slack::wanted(&settings).is_empty(),
    );
    let (do_jira, do_slack) = plan(&settings, &state, started, force, jira_ok, slack_ok);
    let alerts = match (do_jira, do_slack) {
        (true, true) => rounds::together(paths, &settings, &mut state, lang),
        (true, false) => rounds::jira_only(paths, &settings, &mut state, lang),
        (false, true) => rounds::slack_only(paths, &settings, &mut state, lang),
        (false, false) => return,
    };
    deliver::remember(&mut state, &alerts);
    state["last_check"] = json!(now());
    let _ = write_json(&dir(paths).join("state.json"), &state); // before delivering: a crash never repeats news
    deliver::deliver(paths, config, &settings, alerts, lang, &|line| log(paths, line)).await;
}

/// News found outside the rounds (the knowledge base's searches of Slack): remembered and delivered.
async fn announce(paths: &Paths, config: &Config, alerts: Vec<Value>) {
    if alerts.is_empty() {
        return;
    }
    let mut state = state(paths);
    deliver::remember(&mut state, &alerts);
    let _ = write_json(&dir(paths).join("state.json"), &state);
    let lang = crate::mail::accounts::lang(config);
    deliver::deliver(paths, config, &super::settings(config), alerts, lang, &|line| {
        log(paths, line)
    })
    .await;
}

pub fn run_loop(paths: &Paths) -> i32 {
    if !single_instance("AchajaNews") {
        return 0;
    }
    let _ = write_json(&dir(paths).join("run.json"), &json!({"pid": std::process::id()}));
    let Ok(runtime) = crate::runtime::multi_thread() else {
        return 1;
    };
    progress::pause(paths); // a step cut short by the last exit
    loop {
        let config = crate::config::load_or_default(paths);
        if !super::settings(&config).enabled {
            log(paths, "news wylaczone - koncze.");
            return 0;
        }
        runtime.block_on(round(paths, &config, false));
        super::board::run(paths, &config);
        let step = dossier::run(paths, &config);
        runtime.block_on(announce(paths, &config, step.alerts));
        std::thread::sleep(if step.more { NEXT_STEP_AFTER } else { LOOP_EVERY });
    }
}

pub fn print_status(paths: &Paths) {
    let config = crate::config::load_or_default(paths);
    let settings = super::settings(&config);
    let state = state(paths);
    let when = |source: &str| {
        state[source]["last"]
            .as_f64()
            .map(|t| crate::plan::schedule::from_ts(t).format("%H:%M").to_string())
            .unwrap_or_else(|| "nigdy".into())
    };
    let hours = if settings.work_hours.is_empty() {
        "zawsze".to_string()
    } else {
        settings.work_hours.clone()
    };
    println!(
        "wlaczone: {} | godziny pracy: {hours}{} | glos: {} ({}) | telefon: {}",
        settings.enabled,
        if settings.work_days_only { " pon-pt" } else { "" },
        settings.voice,
        settings.voice_hours,
        settings.phone
    );
    println!(
        "Jira: {} co {} min [{}] ostatnio {}",
        settings.jira,
        settings.jira_every / 60.0,
        state["jira"]["status"].as_str().unwrap_or("?"),
        when("jira")
    );
    println!(
        "Slack: {} co {} min [{}] ostatnio {} | DM: {} | wzmianki: {} | kanaly: {}",
        settings.slack,
        settings.slack_every / 60.0,
        state["slack"]["status"].as_str().unwrap_or("?"),
        when("slack"),
        settings.slack_dm,
        settings.slack_mentions,
        settings.channels.join(", ")
    );
    for alert in state["recent"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .take(RECENT_SHOWN)
    {
        println!(
            "- {} | {}",
            alert["title"].as_str().unwrap_or(""),
            alert["text"].as_str().unwrap_or("")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn settings() -> Settings {
        super::super::settings(&Config::new(
            json!({"news": {"jira_minutes": 20, "slack_minutes": 10, "slack_live": false, "work_hours": "08:00-18:00", "work_days_only": true}}),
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
        let settings = settings();
        let at = 100_000.0;
        // Slack due, Jira checked 12 of 20 minutes ago: both together
        let state = json!({"jira": {"last": at - 720.0}, "slack": {"last": at - 600.0}});
        assert_eq!(plan(&settings, &state, at, false, true, true), (true, true));
        // Jira checked 5 minutes ago: Slack alone
        let state = json!({"jira": {"last": at - 300.0}, "slack": {"last": at - 600.0}});
        assert_eq!(plan(&settings, &state, at, false, true, true), (false, true));
        // a disconnected connector is never asked
        assert_eq!(plan(&settings, &json!({}), at, true, false, true), (false, true));
    }

    #[test]
    fn live_slack_every_minute_without_dragging_jira() {
        let settings = super::super::settings(&Config::new(json!({"news": {"jira_minutes": 20}})));
        assert_eq!(settings.slack_every, 60.0);
        let at = 100_000.0;
        // Slack checked a minute ago, Jira 15 of 20 minutes ago: Slack alone
        let state = json!({"jira": {"last": at - 900.0}, "slack": {"last": at - 60.0}});
        assert_eq!(plan(&settings, &state, at, false, true, true), (false, true));
    }

    #[test]
    fn working_hours_and_days() {
        let settings = settings();
        let at = |day, hour| {
            chrono::Local
                .with_ymd_and_hms(2026, 11, day, hour, 0, 0)
                .single()
                .expect("valid date")
        };
        assert!(working(&settings, at(27, 9))); // Friday 9:00
        assert!(!working(&settings, at(27, 19)));
        assert!(!working(&settings, at(28, 9))); // Saturday
    }
}
