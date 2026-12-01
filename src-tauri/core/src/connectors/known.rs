//! The claude.ai connectors Achaja has features for, how their servers are recognized, and which
//! of their tools only read. The tool lists come from the account at run time (inventory.rs);
//! the fallbacks are used only until the first run has reported them.

use std::sync::OnceLock;

use regex::{Regex, RegexBuilder};

pub struct Known {
    pub key: &'static str,
    pub label: &'static str,
    /// A word in the server's name ("claude.ai Atlassian MCP" -> "atlassian").
    pub needle: &'static str,
    /// Reading tools used before the account has reported its own.
    pub fallback: &'static [&'static str],
}

pub const GMAIL: &str = "gmail";
pub const CALENDAR: &str = "calendar";
pub const ATLASSIAN: &str = "atlassian";
pub const SLACK: &str = "slack";
pub const FIGMA: &str = "figma";

pub const ALL: &[Known] = &[
    Known {
        key: GMAIL,
        label: "Gmail",
        needle: "gmail",
        fallback: &["search_threads", "get_thread"],
    },
    Known {
        key: CALENDAR,
        label: "Google Calendar",
        needle: "calendar",
        fallback: &["list_calendars", "list_events", "get_event"],
    },
    Known {
        key: ATLASSIAN,
        label: "Jira i Confluence",
        needle: "atlassian",
        fallback: &[
            "atlassianUserInfo",
            "getAccessibleAtlassianResources",
            "searchJiraIssuesUsingJql",
            "getJiraIssue",
            "searchConfluence",
            "getConfluenceContent",
        ],
    },
    Known {
        key: SLACK,
        label: "Slack",
        needle: "slack",
        fallback: &[
            "slack_search_public_and_private",
            "slack_read_channel",
            "slack_read_thread",
            "slack_search_users",
            "slack_read_user_profile",
        ],
    },
    Known {
        key: FIGMA,
        label: "Figma",
        needle: "figma",
        fallback: &[
            "get_design_context",
            "get_screenshot",
            "get_metadata",
            "get_variable_defs",
        ],
    },
    Known {
        key: "drive",
        label: "Google Drive",
        needle: "drive",
        fallback: &[],
    },
];

/// Where the user connects a claude.ai connector: only claude.ai can do it.
pub const CONNECT_URL: &str = "https://claude.ai/settings/connectors";

/// The key of a known claude.ai connector by its server name.
pub fn key_of(server: &str) -> Option<&'static str> {
    let name = server.to_lowercase();
    if !name.starts_with("claude.ai ") {
        return None;
    }
    ALL.iter()
        .find(|known| name.contains(known.needle))
        .map(|known| known.key)
}

pub fn get(key: &str) -> Option<&'static Known> {
    ALL.iter().find(|known| known.key == key)
}

/// A tool that only reads: its name says so and the gate would not stop it.
pub fn reads_only(tool: &str) -> bool {
    static READ: OnceLock<Option<Regex>> = OnceLock::new();
    let read = READ.get_or_init(|| {
        RegexBuilder::new(r"^(?:slack_)?(?:get|list|search|read|query|fetch|lookup)|^atlassianuserinfo$|^executeread$")
            .case_insensitive(true)
            .build()
            .ok()
    });
    read.as_ref().is_some_and(|pattern| pattern.is_match(tool)) && !crate::hooks::gate::mcp_risky(tool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_servers_and_reading_tools() {
        assert_eq!(key_of("claude.ai Atlassian MCP"), Some(ATLASSIAN));
        assert_eq!(key_of("claude.ai Google Calendar"), Some(CALENDAR));
        assert_eq!(key_of("claude.ai Slack"), Some(SLACK));
        assert_eq!(key_of("claude.ai Figma"), Some(FIGMA));
        assert_eq!(key_of("slack"), None, "a local server is not the claude.ai connector");
        assert!(reads_only("searchJiraIssuesUsingJql") && reads_only("slack_read_thread") && reads_only("executeRead"));
        assert!(!reads_only("slack_send_message") && !reads_only("createJiraIssue") && !reads_only("executeWrite"));
        assert!(ALL.iter().all(|k| k.fallback.iter().all(|t| reads_only(t))));
    }
}
