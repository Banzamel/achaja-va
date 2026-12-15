//! Jira and Slack in ONE read-only run when both are due: one Claude start, one system prompt,
//! one MCP handshake instead of two - about half the cost of the background checks. Each part
//! keeps its own rules and its own list in the answer.

use serde_json::{json, Value};

use super::{jira, slack, Settings};
use crate::connectors::known::{ATLASSIAN, SLACK};
use crate::connectors::{Ask, Statuses};
use crate::paths::Paths;
use crate::tokens::ledger::{self, Entry};

pub struct Both {
    pub statuses: Statuses,
    pub cloud_id: String,
    pub site_url: String,
    /// None when that part could not be checked.
    pub jira: Option<Vec<Value>>,
    pub jira_open: Option<Value>,
    pub slack: Option<Vec<Value>>,
}

fn schema() -> Value {
    json!({"type": "object", "properties": {
        "cloud_id": {"type": "string"},
        "site_url": {"type": "string"},
        "jira": {"type": "array", "items": jira::item_schema()},
        "jira_open": jira::open_schema(),
        "slack": {"type": "array", "items": slack::item_schema()}},
        "required": ["cloud_id", "site_url", "jira", "jira_open", "slack"]})
}

pub fn system(lang: &str) -> String {
    format!(
        "You do two checks for one person and answer both in one JSON: \"jira\" and \"slack\".\n\n## Jira\n{}\n\n## Slack\n{}",
        jira::system(lang).replace("Your final output is the requested JSON.", ""),
        slack::system(lang).replace("Your final output is the requested JSON.", "")
    )
}

pub fn prompt(
    settings: &Settings,
    jira_since: f64,
    cloud_id: &str,
    slack_since: f64,
    seen: &[String],
    issues_hint: &str,
) -> String {
    format!("JIRA: {}\n\nSLACK: {}{issues_hint}\n\nReturn the JSON with both lists (an empty list when there is nothing); my open Jira issues go to \"jira_open\".", jira::task(jira_since, cloud_id), slack::task(settings, slack_since, seen))
}

pub fn fetch(
    paths: &Paths,
    settings: &Settings,
    lang: &str,
    jira_since: f64,
    cloud_id: &str,
    slack_since: f64,
    seen: &[String],
) -> Option<Both> {
    let system = system(lang);
    let prompt = prompt(
        settings,
        jira_since,
        cloud_id,
        slack_since,
        seen,
        &super::dossier::issues_hint(paths),
    );
    let schema = schema();
    let ask = Ask {
        model: &settings.model,
        system: &system,
        prompt: &prompt,
        schema: &schema,
        parts: &[(ATLASSIAN, Some(jira::ONLY)), (SLACK, None)],
    };
    let answer = crate::connectors::ask(paths, &ask)?;
    if answer.result.is_object() {
        ledger::append(paths, &Entry::from_result("news", "Jira + Slack", &answer.result, ""));
    }
    let out = answer.output.unwrap_or(Value::Null);
    let list = |k: &str| out[k].as_array().cloned();
    Some(Both {
        statuses: answer.inventory.statuses(),
        cloud_id: out["cloud_id"].as_str().unwrap_or(cloud_id).to_string(),
        site_url: out["site_url"].as_str().unwrap_or("").to_string(),
        jira: list("jira"),
        jira_open: Some(out["jira_open"].clone()).filter(Value::is_array),
        slack: list("slack"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_prompt_with_both_tasks() {
        let settings = super::super::settings(&crate::config::Config::new(json!({})));
        let prompt = prompt(&settings, 0.0, "c-1", 0.0, &[], "");
        assert!(prompt.contains("JIRA: Use cloudId c-1.") && prompt.contains("SLACK: Find, newest first"));
        assert!(system("pl").contains("## Jira") && system("pl").contains("## Slack"));
        assert_eq!(schema()["required"].as_array().map(Vec::len), Some(5));
    }
}
