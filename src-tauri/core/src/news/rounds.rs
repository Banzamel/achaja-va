//! One check of Jira, of Slack, or of both in one run, and what each answer leaves in the state:
//! the new moment to look from, the connector's status, the remembered ids and the alerts.

use serde_json::{json, Value};

use super::check::{fresh, log, strings};
use super::{alert, both, jira, mentions, slack, Settings};
use crate::connectors::Statuses;
use crate::json::now;
use crate::paths::Paths;

/// Half an hour: after this a "not connected" connector is asked again.
const ASK_AGAIN_AFTER: f64 = 1800.0;

/// False when Claude Code said lately that the connector is not connected: no model call then
/// (the Integrations page or a run after half an hour asks again).
pub fn worth_asking(paths: &Paths, key: &str) -> bool {
    let inventory = crate::connectors::inventory::load(paths);
    now() - inventory.at > ASK_AGAIN_AFTER || inventory.status(key) == Some("connected")
}

fn status(statuses: &Statuses, key: &str) -> String {
    statuses.get(key).cloned().unwrap_or_else(|| "brak".into())
}

fn take_jira(
    paths: &Paths,
    state: &mut Value,
    started: f64,
    status: String,
    cloud: String,
    site: String,
    items: Option<Vec<Value>>,
    open: Option<Value>,
    lang: &str,
) -> Vec<Value> {
    // the site is asked for only while unknown (site_cloud), so an empty answer keeps the old one
    let site = if site.is_empty() {
        string(&state["jira"]["site"])
    } else {
        site
    };
    if let Some(open) = open.filter(|_| status == "connected") {
        state["jira_open"] = open; // the Today panel's "my tasks"
    }
    state["jira"]["status"] = json!(status);
    state["jira"]["last"] = json!(started);
    let Some(items) = items.filter(|_| status == "connected") else {
        log(paths, &format!("Jira: bez odczytu (konektor: {status})."));
        return Vec::new();
    };
    let (new, seen) = fresh(&items, &strings(&state["jira"]["seen"]), jira::id);
    state["jira"] =
        json!({"since": started, "last": started, "status": status, "cloud_id": cloud, "site": site, "seen": seen});
    mentions::remember(state, &new);
    log(
        paths,
        &format!("Jira: zmienionych {}, nowych {}", items.len(), new.len()),
    );
    new.iter()
        .filter(|item| item["notify"] == json!(true))
        .filter_map(|item| alert::from_jira(item, lang))
        .collect()
}

fn take_slack(
    paths: &Paths,
    state: &mut Value,
    started: f64,
    status: String,
    items: Option<Vec<Value>>,
    lang: &str,
) -> Vec<Value> {
    state["slack"]["status"] = json!(status);
    state["slack"]["last"] = json!(started);
    let Some(items) = items.filter(|_| status == "connected") else {
        log(paths, &format!("Slack: bez odczytu (konektor: {status})."));
        return Vec::new();
    };
    let id = |item: &Value| item["id"].as_str().unwrap_or("").to_string();
    let (mut new, seen) = fresh(&items, &strings(&state["slack"]["seen"]), id);
    super::dossier::take_slack(paths, &mut new);
    state["slack"] = json!({"since": started, "last": started, "status": status, "seen": seen});
    log(
        paths,
        &format!("Slack: wiadomosci {}, nowych {}", items.len(), new.len()),
    );
    new.iter()
        .filter(|item| item["notify"] == json!(true))
        .filter_map(|item| alert::from_slack(item, lang))
        .collect()
}

fn string(value: &Value) -> String {
    value.as_str().unwrap_or("").to_string()
}

/// The remembered cloudId, or empty while the site's url is not known: then the check looks the
/// site up (one cheap call) and learns both.
fn site_cloud(state: &Value) -> String {
    if string(&state["jira"]["site"]).is_empty() {
        return String::new();
    }
    string(&state["jira"]["cloud_id"])
}

fn since(state: &Value, key: &str, started: f64, every: f64) -> f64 {
    state[key]["since"].as_f64().unwrap_or(started - every)
}

pub fn jira_only(paths: &Paths, settings: &Settings, state: &mut Value, lang: &str) -> Vec<Value> {
    let started = now();
    let cloud = site_cloud(state);
    let (statuses, cloud, site, items, open) = jira::fetch(
        paths,
        settings,
        lang,
        since(state, "jira", started, settings.jira_every),
        &cloud,
    );
    take_jira(
        paths,
        state,
        started,
        status(&statuses, "atlassian"),
        cloud,
        site,
        items,
        open,
        lang,
    )
}

pub fn slack_only(paths: &Paths, settings: &Settings, state: &mut Value, lang: &str) -> Vec<Value> {
    let started = now();
    let (statuses, items) = slack::fetch(
        paths,
        settings,
        lang,
        since(state, "slack", started, settings.slack_every),
        &strings(&state["slack"]["seen"]),
    );
    take_slack(paths, state, started, status(&statuses, "slack"), items, lang)
}

/// Both in one run; when that run fails, each on its own.
pub fn together(paths: &Paths, settings: &Settings, state: &mut Value, lang: &str) -> Vec<Value> {
    let started = now();
    let cloud = site_cloud(state);
    let seen = strings(&state["slack"]["seen"]);
    let Some(answer) = both::fetch(
        paths,
        settings,
        lang,
        since(state, "jira", started, settings.jira_every),
        &cloud,
        since(state, "slack", started, settings.slack_every),
        &seen,
    ) else {
        let mut out = jira_only(paths, settings, state, lang);
        out.extend(slack_only(paths, settings, state, lang));
        return out;
    };
    log(paths, "Jira i Slack w jednym sprawdzeniu.");
    let mut out = take_jira(
        paths,
        state,
        started,
        status(&answer.statuses, "atlassian"),
        answer.cloud_id,
        answer.site_url,
        answer.jira,
        answer.jira_open,
        lang,
    );
    out.extend(take_slack(
        paths,
        state,
        started,
        status(&answer.statuses, "slack"),
        answer.slack,
        lang,
    ));
    out
}
