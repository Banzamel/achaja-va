//! The tools one background check may use: the reading tools of one connector, nothing else.
//! Everything else on the account - the other servers whole and this server's writing tools -
//! is refused explicitly as well (dontAsk already refuses what is not allowed; this is the
//! second lock).

use super::inventory::{prefix_of, Inventory};
use super::known::{self, reads_only};

pub struct Scope {
    pub allowed: Vec<String>,
    pub denied: Vec<String>,
}

/// One connector of a scope and, optionally, the only reading tools it may use.
pub type Part<'a> = (&'a str, Option<&'a [&'a str]>);

/// The scope of several connectors at once (one run that reads Jira and Slack together).
pub fn scope_of(inventory: &Inventory, parts: &[Part]) -> Scope {
    let keys: Vec<&str> = parts.iter().map(|(key, _)| *key).collect();
    let mut allowed = Vec::new();
    let mut denied = Vec::new();
    for (key, only) in parts {
        let one = scope(inventory, key, *only);
        allowed.extend(one.allowed);
        // the other connectors of this run are not "other servers"
        denied.extend(one.denied.into_iter().filter(|denial| {
            !inventory.servers.iter().any(|server| {
                keys.contains(&server.known.as_deref().unwrap_or("")) && *denial == server.prefix.trim_end_matches('_')
            })
        }));
    }
    denied.sort();
    denied.dedup();
    Scope { allowed, denied }
}

/// The scope for connector `key`; `only` narrows its reading tools further (Gmail needs two).
pub fn scope(inventory: &Inventory, key: &str, only: Option<&[&str]>) -> Scope {
    let wanted = |tool: &str| reads_only(tool) && only.is_none_or(|names| names.contains(&tool));
    let mut allowed = Vec::new();
    let mut denied = Vec::new();
    let mine: Vec<_> = inventory
        .servers
        .iter()
        .filter(|server| server.known.as_deref() == Some(key))
        .collect();
    for server in &mine {
        for tool in &server.tools {
            if wanted(tool) {
                allowed.push(format!("{}{tool}", server.prefix));
            } else {
                denied.push(format!("{}{tool}", server.prefix));
            }
        }
    }
    if allowed.is_empty() {
        // not reported yet: the known reading tools under the server's usual name
        let connector = known::get(key);
        let prefixes: Vec<String> = if mine.is_empty() {
            connector
                .map(|connector| vec![prefix_of(&format!("claude.ai {}", fallback_name(connector.key)))])
                .unwrap_or_default()
        } else {
            mine.iter().map(|server| server.prefix.clone()).collect()
        };
        for prefix in &prefixes {
            for tool in connector
                .map_or(&[][..], |connector| connector.fallback)
                .iter()
                .filter(|tool| wanted(tool))
            {
                allowed.push(format!("{prefix}{tool}"));
            }
        }
    }
    for server in inventory
        .servers
        .iter()
        .filter(|server| server.known.as_deref() != Some(key))
    {
        denied.push(server.prefix.trim_end_matches('_').to_string());
    }
    Scope { allowed, denied }
}

/// True when connector `key` has one of these tools.
pub fn offers(inventory: &Inventory, key: &str, tools: &[&str]) -> bool {
    inventory
        .servers
        .iter()
        .filter(|server| server.known.as_deref() == Some(key))
        .any(|server| server.tools.iter().any(|tool| tools.contains(&tool.as_str())))
}

/// Also allows these writing tools of connector `key`, for a change the user has just confirmed.
pub fn allow_writing(scope: &mut Scope, inventory: &Inventory, key: &str, tools: &[&str]) {
    for server in inventory
        .servers
        .iter()
        .filter(|server| server.known.as_deref() == Some(key))
    {
        for tool in server.tools.iter().filter(|tool| tools.contains(&tool.as_str())) {
            let name = format!("{}{tool}", server.prefix);
            scope.denied.retain(|denied| *denied != name);
            scope.allowed.push(name);
        }
    }
}

/// The server's name on claude.ai, for the fallback before the first report.
fn fallback_name(key: &str) -> &'static str {
    match key {
        known::GMAIL => "Gmail",
        known::CALENDAR => "Google Calendar",
        known::ATLASSIAN => "Atlassian MCP",
        known::SLACK => "Slack",
        known::FIGMA => "Figma",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connectors::inventory::Server;

    fn server(name: &str, tools: &[&str]) -> Server {
        Server {
            name: name.into(),
            status: "connected".into(),
            prefix: prefix_of(name),
            tools: tools.iter().map(|tool| tool.to_string()).collect(),
            known: known::key_of(name).map(str::to_string),
            claude_ai: true,
        }
    }

    #[test]
    fn reading_tools_of_one_connector_only() {
        let inventory = Inventory {
            at: 1.0,
            servers: vec![
                server("claude.ai Slack", &["slack_read_channel", "slack_send_message"]),
                server("claude.ai Gmail", &["search_threads"]),
            ],
        };
        let scope = scope(&inventory, "slack", None);
        assert_eq!(scope.allowed, vec!["mcp__claude_ai_Slack__slack_read_channel"]);
        assert!(scope
            .denied
            .contains(&"mcp__claude_ai_Slack__slack_send_message".to_string()));
        assert!(scope.denied.contains(&"mcp__claude_ai_Gmail".to_string()));
    }

    #[test]
    fn two_connectors_in_one_run() {
        let inventory = Inventory {
            at: 1.0,
            servers: vec![
                server("claude.ai Slack", &["slack_read_channel", "slack_send_message"]),
                server("claude.ai Atlassian MCP", &["getJiraIssue", "createJiraIssue"]),
                server("claude.ai Gmail", &["search_threads"]),
            ],
        };
        let scope = scope_of(&inventory, &[("slack", None), ("atlassian", Some(&["getJiraIssue"]))]);
        assert_eq!(
            scope.allowed,
            vec![
                "mcp__claude_ai_Slack__slack_read_channel",
                "mcp__claude_ai_Atlassian_MCP__getJiraIssue"
            ]
        );
        assert!(scope.denied.contains(&"mcp__claude_ai_Gmail".to_string()));
        assert!(!scope.denied.contains(&"mcp__claude_ai_Slack".to_string()));
        assert!(scope
            .denied
            .contains(&"mcp__claude_ai_Atlassian_MCP__createJiraIssue".to_string()));
    }

    #[test]
    fn writes_only_with_the_named_tools() {
        let inventory = Inventory {
            at: 1.0,
            servers: vec![server(
                "claude.ai Atlassian MCP",
                &["getJiraIssue", "transitionJiraIssue", "createJiraIssue"],
            )],
        };
        let mut scope = scope(&inventory, "atlassian", Some(&["getJiraIssue"]));
        allow_writing(&mut scope, &inventory, "atlassian", &["transitionJiraIssue"]);
        let name = |tool: &str| format!("mcp__claude_ai_Atlassian_MCP__{tool}");
        assert_eq!(scope.allowed, [name("getJiraIssue"), name("transitionJiraIssue")]);
        assert_eq!(scope.denied, [name("createJiraIssue")]);
        assert!(offers(&inventory, "atlassian", &["transitionJiraIssue"]));
        assert!(!offers(&inventory, "atlassian", &["editJiraIssue"]));
    }

    #[test]
    fn falls_back_before_the_first_report() {
        let scope = scope(&Inventory::default(), "gmail", Some(&["search_threads", "get_thread"]));
        assert_eq!(
            scope.allowed,
            vec![
                "mcp__claude_ai_Gmail__search_threads",
                "mcp__claude_ai_Gmail__get_thread"
            ]
        );
    }
}
