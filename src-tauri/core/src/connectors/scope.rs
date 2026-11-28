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
pub fn scope_of(inv: &Inventory, parts: &[Part]) -> Scope {
    let keys: Vec<&str> = parts.iter().map(|(k, _)| *k).collect();
    let mut allowed = Vec::new();
    let mut denied = Vec::new();
    for (key, only) in parts {
        let one = scope(inv, key, *only);
        allowed.extend(one.allowed);
        // the other connectors of this run are not "other servers"
        denied.extend(one.denied.into_iter().filter(|d| {
            !inv.servers
                .iter()
                .any(|s| keys.contains(&s.known.as_deref().unwrap_or("")) && *d == s.prefix.trim_end_matches('_'))
        }));
    }
    denied.sort();
    denied.dedup();
    Scope { allowed, denied }
}

/// The scope for connector `key`; `only` narrows its reading tools further (Gmail needs two).
pub fn scope(inv: &Inventory, key: &str, only: Option<&[&str]>) -> Scope {
    let wanted = |t: &str| reads_only(t) && only.is_none_or(|o| o.contains(&t));
    let mut allowed = Vec::new();
    let mut denied = Vec::new();
    let mine: Vec<_> = inv.servers.iter().filter(|s| s.known.as_deref() == Some(key)).collect();
    for s in &mine {
        for t in &s.tools {
            if wanted(t) {
                allowed.push(format!("{}{t}", s.prefix));
            } else {
                denied.push(format!("{}{t}", s.prefix));
            }
        }
    }
    if allowed.is_empty() {
        // not reported yet: the known reading tools under the server's usual name
        let k = known::get(key);
        let prefixes: Vec<String> = if mine.is_empty() {
            k.map(|k| vec![prefix_of(&format!("claude.ai {}", fallback_name(k.key)))])
                .unwrap_or_default()
        } else {
            mine.iter().map(|s| s.prefix.clone()).collect()
        };
        for p in &prefixes {
            for t in k.map_or(&[][..], |k| k.fallback).iter().filter(|t| wanted(t)) {
                allowed.push(format!("{p}{t}"));
            }
        }
    }
    for s in inv.servers.iter().filter(|s| s.known.as_deref() != Some(key)) {
        denied.push(s.prefix.trim_end_matches('_').to_string());
    }
    Scope { allowed, denied }
}

/// The server's name on claude.ai, for the fallback before the first report.
fn fallback_name(key: &str) -> &'static str {
    match key {
        known::GMAIL => "Gmail",
        known::CALENDAR => "Google Calendar",
        known::ATLASSIAN => "Atlassian MCP",
        known::SLACK => "Slack",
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
            tools: tools.iter().map(|t| t.to_string()).collect(),
            known: known::key_of(name).map(str::to_string),
            claude_ai: true,
        }
    }

    #[test]
    fn reading_tools_of_one_connector_only() {
        let inv = Inventory {
            at: 1.0,
            servers: vec![
                server("claude.ai Slack", &["slack_read_channel", "slack_send_message"]),
                server("claude.ai Gmail", &["search_threads"]),
            ],
        };
        let s = scope(&inv, "slack", None);
        assert_eq!(s.allowed, vec!["mcp__claude_ai_Slack__slack_read_channel"]);
        assert!(s
            .denied
            .contains(&"mcp__claude_ai_Slack__slack_send_message".to_string()));
        assert!(s.denied.contains(&"mcp__claude_ai_Gmail".to_string()));
    }

    #[test]
    fn two_connectors_in_one_run() {
        let inv = Inventory {
            at: 1.0,
            servers: vec![
                server("claude.ai Slack", &["slack_read_channel", "slack_send_message"]),
                server("claude.ai Atlassian MCP", &["getJiraIssue", "createJiraIssue"]),
                server("claude.ai Gmail", &["search_threads"]),
            ],
        };
        let s = scope_of(&inv, &[("slack", None), ("atlassian", Some(&["getJiraIssue"]))]);
        assert_eq!(
            s.allowed,
            vec![
                "mcp__claude_ai_Slack__slack_read_channel",
                "mcp__claude_ai_Atlassian_MCP__getJiraIssue"
            ]
        );
        assert!(s.denied.contains(&"mcp__claude_ai_Gmail".to_string()));
        assert!(!s.denied.contains(&"mcp__claude_ai_Slack".to_string()));
        assert!(s
            .denied
            .contains(&"mcp__claude_ai_Atlassian_MCP__createJiraIssue".to_string()));
    }

    #[test]
    fn falls_back_before_the_first_report() {
        let s = scope(&Inventory::default(), "gmail", Some(&["search_threads", "get_thread"]));
        assert_eq!(
            s.allowed,
            vec![
                "mcp__claude_ai_Gmail__search_threads",
                "mcp__claude_ai_Gmail__get_thread"
            ]
        );
    }
}
