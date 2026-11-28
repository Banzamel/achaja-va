//! Every MCP server Claude Code sees on this account (the claude.ai connectors, the workspace's
//! .mcp.json, the user's plugins) with its status and tools, as the init event of a stream-json
//! run reports them. Kept in state\connectors.json, so the Integrations page and the read-only
//! scopes of the background checks work without starting claude again.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::known;
use crate::json::{now, read_json, write_json};
use crate::paths::Paths;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Server {
    /// As Claude Code names it: "claude.ai Gmail", "home-assistant".
    pub name: String,
    /// "connected", "needs-auth", "failed", "pending", ...
    pub status: String,
    /// The tool-name prefix: "mcp__claude_ai_Gmail__".
    pub prefix: String,
    /// The tools without the prefix (empty while the server is not connected).
    pub tools: Vec<String>,
    /// The key of a connector Achaja knows ("gmail", "slack"), if it is one.
    pub known: Option<String>,
    /// A claude.ai connector (connected on claude.ai, not in Achaja's files).
    pub claude_ai: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Inventory {
    pub at: f64,
    pub servers: Vec<Server>,
}

/// Claude Code's own rule for tool names: anything outside [A-Za-z0-9_-] becomes "_".
pub fn prefix_of(name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() || letter == '_' || letter == '-' {
                letter
            } else {
                '_'
            }
        })
        .collect();
    format!("mcp__{safe}__")
}

/// The servers of one init event.
pub fn from_init(event: &Value) -> Vec<Server> {
    let tools: Vec<&str> = event["tools"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    event["mcp_servers"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|server| {
                    let name = server["name"].as_str()?.to_string();
                    let prefix = prefix_of(&name);
                    let own = tools
                        .iter()
                        .filter_map(|t| t.strip_prefix(prefix.as_str()))
                        .map(str::to_string)
                        .collect();
                    let known = known::key_of(&name).map(str::to_string);
                    let claude_ai = name.starts_with("claude.ai ");
                    Some(Server {
                        name,
                        status: server["status"].as_str().unwrap_or("").to_string(),
                        prefix,
                        tools: own,
                        known,
                        claude_ai,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

impl Inventory {
    /// The status of a known connector; with two servers of one kind (Atlassian MCP and Rovo)
    /// a connected one wins.
    pub fn status(&self, key: &str) -> Option<&str> {
        let mut of_key = self.servers.iter().filter(|s| s.known.as_deref() == Some(key));
        let first = of_key.next()?;
        if first.status == "connected" {
            return Some("connected");
        }
        Some(
            of_key
                .find(|s| s.status == "connected")
                .map_or(first.status.as_str(), |s| s.status.as_str()),
        )
    }

    /// "gmail" -> "connected" for every known connector on the account.
    pub fn statuses(&self) -> super::Statuses {
        let mut out = super::Statuses::new();
        for key in self.servers.iter().filter_map(|s| s.known.as_deref()) {
            if let Some(status) = self.status(key) {
                out.insert(key.to_string(), status.to_string());
            }
        }
        out
    }
}

fn file(paths: &Paths) -> std::path::PathBuf {
    paths.state().join("connectors.json")
}

pub fn load(paths: &Paths) -> Inventory {
    read_json(&file(paths), Inventory::default())
}

/// Saves what a run has just seen; an init without servers (claude failed early) keeps the old.
pub fn save(paths: &Paths, servers: Vec<Server>) -> Inventory {
    if servers.is_empty() {
        return load(paths);
    }
    let inventory = Inventory { at: now(), servers };
    let _ = write_json(&file(paths), &inventory);
    inventory
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn servers_tools_and_known_keys() {
        let event = json!({"mcp_servers": [
            {"name": "claude.ai Atlassian Rovo", "status": "needs-auth"},
            {"name": "claude.ai Atlassian MCP", "status": "connected"},
            {"name": "home-assistant", "status": "failed"}],
            "tools": ["Bash", "mcp__claude_ai_Atlassian_MCP__getJiraIssue", "mcp__claude_ai_Atlassian_MCP__searchConfluence"]});
        let inventory = Inventory {
            at: 1.0,
            servers: from_init(&event),
        };
        assert_eq!(inventory.servers.len(), 3);
        assert_eq!(inventory.servers[1].tools, vec!["getJiraIssue", "searchConfluence"]);
        assert!(inventory.servers[1].claude_ai && !inventory.servers[2].claude_ai);
        assert_eq!(inventory.status("atlassian"), Some("connected"));
        assert_eq!(inventory.status("slack"), None);
        assert_eq!(
            prefix_of("claude.ai Google Calendar"),
            "mcp__claude_ai_Google_Calendar__"
        );
    }
}
