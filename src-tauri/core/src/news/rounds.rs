//! One check of Jira, of Slack, or of both in one run, and what each answer leaves in the state:
//! the new moment to look from, the connector's status, the remembered ids and the alerts.

use serde_json::{json, Value};

use super::check::{fresh, log, strings};
use super::{alert, both, jira, slack, Settings};
use crate::connectors::Statuses;
use crate::json::now;
use crate::paths::Paths;

/// False when Claude Code said lately that the connector is not connected: no model call then
/// (the Integrations page or a run after half an hour asks again).
pub fn worth_asking(paths: &Paths, key: &str) -> bool {
    let inv = crate::connectors::inventory::load(paths);
    now() - inv.at > 1800.0 || inv.status(key) == Some("connected")
}

fn status(statuses: &Statuses, key: &str) -> String {
    statuses.get(key).cloned().unwrap_or_else(|| "brak".into())
}

fn take_jira(
    paths: &Paths,
    st: &mut Value,
    started: f64,
    status: String,
    cloud: String,
    items: Option<Vec<Value>>,
    open: Option<Value>,
    lang: &str,
) -> Vec<Value> {
    if let Some(open) = open.filter(|_| status == "connected") {
        st["jira_open"] = open; // the Today panel's "my tasks"
    }
    st["jira"]["status"] = json!(status);
    st["jira"]["last"] = json!(started);
    let Some(items) = items.filter(|_| status == "connected") else {
        log(paths, &format!("Jira: bez odczytu (konektor: {status})."));
        return Vec::new();
    };
    let (new, seen) = fresh(&items, &strings(&st["jira"]["seen"]), jira::id);
    st["jira"] = json!({"since": started, "last": started, "status": status, "cloud_id": cloud, "seen": seen});
    log(
        paths,
        &format!("Jira: zmienionych {}, nowych {}", items.len(), new.len()),
    );
    new.iter()
        .filter(|i| i["notify"] == json!(true))
        .filter_map(|i| alert::from_jira(i, lang))
        .collect()
}

fn take_slack(
    paths: &Paths,
    st: &mut Value,
    started: f64,
    status: String,
    items: Option<Vec<Value>>,
    lang: &str,
) -> Vec<Value> {
    st["slack"]["status"] = json!(status);
    st["slack"]["last"] = json!(started);
    let Some(items) = items.filter(|_| status == "connected") else {
        log(paths, &format!("Slack: bez odczytu (konektor: {status})."));
        return Vec::new();
    };
    let id = |i: &Value| i["id"].as_str().unwrap_or("").to_string();
    let (new, seen) = fresh(&items, &strings(&st["slack"]["seen"]), id);
    st["slack"] = json!({"since": started, "last": started, "status": status, "seen": seen});
    log(
        paths,
        &format!("Slack: wiadomosci {}, nowych {}", items.len(), new.len()),
    );
    new.iter()
        .filter(|i| i["notify"] == json!(true))
        .filter_map(|i| alert::from_slack(i, lang))
        .collect()
}

fn since(st: &Value, key: &str, started: f64, every: f64) -> f64 {
    st[key]["since"].as_f64().unwrap_or(started - every)
}

pub fn jira_only(paths: &Paths, s: &Settings, st: &mut Value, lang: &str) -> Vec<Value> {
    let started = now();
    let cloud = st["jira"]["cloud_id"].as_str().unwrap_or("").to_string();
    let (statuses, cloud, items, open) = jira::fetch(paths, s, lang, since(st, "jira", started, s.jira_every), &cloud);
    take_jira(
        paths,
        st,
        started,
        status(&statuses, "atlassian"),
        cloud,
        items,
        open,
        lang,
    )
}

pub fn slack_only(paths: &Paths, s: &Settings, st: &mut Value, lang: &str) -> Vec<Value> {
    let started = now();
    let (statuses, items) = slack::fetch(
        paths,
        s,
        lang,
        since(st, "slack", started, s.slack_every),
        &strings(&st["slack"]["seen"]),
    );
    take_slack(paths, st, started, status(&statuses, "slack"), items, lang)
}

/// Both in one run; when that run fails, each on its own.
pub fn together(paths: &Paths, s: &Settings, st: &mut Value, lang: &str) -> Vec<Value> {
    let started = now();
    let cloud = st["jira"]["cloud_id"].as_str().unwrap_or("").to_string();
    let seen = strings(&st["slack"]["seen"]);
    let Some(b) = both::fetch(
        paths,
        s,
        lang,
        since(st, "jira", started, s.jira_every),
        &cloud,
        since(st, "slack", started, s.slack_every),
        &seen,
    ) else {
        let mut out = jira_only(paths, s, st, lang);
        out.extend(slack_only(paths, s, st, lang));
        return out;
    };
    log(paths, "Jira i Slack w jednym sprawdzeniu.");
    let mut out = take_jira(
        paths,
        st,
        started,
        status(&b.statuses, "atlassian"),
        b.cloud_id,
        b.jira,
        b.jira_open,
        lang,
    );
    out.extend(take_slack(
        paths,
        st,
        started,
        status(&b.statuses, "slack"),
        b.slack,
        lang,
    ));
    out
}
