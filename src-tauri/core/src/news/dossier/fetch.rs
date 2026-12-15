//! One reading of a few issues: Jira, and Slack when it is connected and on, in one run with
//! reading tools only.

use serde_json::Value;

use super::prompt;
use crate::connectors::known::{ATLASSIAN, SLACK};
use crate::connectors::scope::Part;
use crate::connectors::Ask;
use crate::knowledge::issue::model::Dossier;
use crate::paths::Paths;
use crate::tokens::ledger::{self, Entry};

const ONLY: &[&str] = &["atlassianUserInfo", "getJiraIssue", "executeRead"];

pub struct Reading {
    pub issues: Vec<Value>,
    /// The Slack searches worked (also when they found nothing).
    pub slack: bool,
}

/// None when the run did not work at all.
pub fn fetch(
    paths: &Paths,
    model: &str,
    lang: &str,
    cloud_id: &str,
    dossiers: &[Dossier],
    slack: bool,
) -> Option<Reading> {
    let system = prompt::system(lang);
    let prompt = prompt::prompt(cloud_id, dossiers, slack);
    let schema = prompt::schema();
    let mut parts: Vec<Part> = vec![(ATLASSIAN, Some(ONLY))];
    if slack {
        parts.push((SLACK, None));
    }
    let ask = Ask {
        model,
        system: &system,
        prompt: &prompt,
        schema: &schema,
        parts: &parts,
    };
    let answer = crate::connectors::ask(paths, &ask)?;
    if answer.result.is_object() {
        ledger::append(
            paths,
            &Entry::from_result("news", "Jira (baza wiedzy)", &answer.result, ""),
        );
    }
    let output = answer.output?;
    Some(Reading {
        issues: output["issues"].as_array().cloned().unwrap_or_default(),
        slack: slack && output["slack_read"] == Value::Bool(true),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_reading_tools() {
        assert!(ONLY.iter().all(|tool| crate::connectors::known::reads_only(tool)));
    }
}
