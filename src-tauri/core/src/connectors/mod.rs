//! The MCP servers of the Claude account, for every feature that reads one in the background
//! (phone alerts from Gmail and Calendar, news from Jira and Slack, the morning review) and for
//! the Integrations page: what is connected, which tools it has, and a read-only `claude -p`.

pub mod inventory;
pub mod known;
pub mod local;
#[cfg(test)]
mod local_tests;
pub mod run;
pub mod scope;
pub mod secrets;
pub mod switch;

pub use run::{ask, probe, Answer, Ask};

/// "gmail" / "calendar" / "atlassian" / "slack" -> the status Claude Code reported
/// ("connected", "needs-auth", ...).
pub type Statuses = std::collections::BTreeMap<String, String>;
