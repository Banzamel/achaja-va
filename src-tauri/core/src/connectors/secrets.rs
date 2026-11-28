//! Secret values of the user's own MCP servers (API keys, bearer tokens): kept in
//! state\mcp_secrets.json and written into .mcp.json only as ${ACHAJA_MCP_<SERVER>_<KEY>}, which
//! Claude Code expands from the environment the session is started with - like ${HA_TOKEN}.
//! The window never receives them back; it only learns that one is saved.

use std::collections::BTreeMap;

use crate::error::Result;
use crate::json::{read_json, write_json};
use crate::paths::Paths;

type Store = BTreeMap<String, String>;

fn file(paths: &Paths) -> std::path::PathBuf {
    paths.state_file("mcp_secrets.json")
}

fn upper(text: &str) -> String {
    text.chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() {
                letter.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

/// The environment variable of one secret: ACHAJA_MCP_JIRA_LOCAL_AUTHORIZATION.
pub fn var(server: &str, key: &str) -> String {
    format!("ACHAJA_MCP_{}_{}", upper(server), upper(key))
}

/// "${VAR}" -> VAR, when the value is exactly a reference to one of our secrets.
pub fn reference(value: &str) -> Option<&str> {
    value
        .strip_prefix("${")
        .and_then(|name| name.strip_suffix('}'))
        .filter(|name| name.starts_with("ACHAJA_MCP_"))
}

pub fn has(paths: &Paths, var: &str) -> bool {
    read_json::<Store>(&file(paths), Store::new())
        .get(var)
        .is_some_and(|secret| !secret.is_empty())
}

pub fn set(paths: &Paths, var: &str, value: &str) -> Result<()> {
    let mut store: Store = read_json(&file(paths), Store::new());
    store.insert(var.to_string(), value.to_string());
    write_json(&file(paths), &store)
}

/// Drops the secrets of a server (removed or renamed).
pub fn forget(paths: &Paths, server: &str) -> Result<()> {
    let prefix = format!("ACHAJA_MCP_{}_", upper(server));
    let mut store: Store = read_json(&file(paths), Store::new());
    store.retain(|var, _| !var.starts_with(&prefix));
    write_json(&file(paths), &store)
}

/// For the environment of the Claude sessions that read .mcp.json.
pub fn env(paths: &Paths) -> Vec<(String, String)> {
    read_json::<Store>(&file(paths), Store::new())
        .into_iter()
        .filter(|(_, secret)| !secret.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_store_and_forget() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        assert_eq!(var("jira-local", "X-Api-Key"), "ACHAJA_MCP_JIRA_LOCAL_X_API_KEY");
        assert_eq!(reference("${ACHAJA_MCP_A_B}"), Some("ACHAJA_MCP_A_B"));
        assert_eq!(reference("Bearer ${HA_TOKEN}"), None);
        set(&paths, "ACHAJA_MCP_A_B", "s3cret").unwrap();
        assert!(has(&paths, "ACHAJA_MCP_A_B"));
        assert_eq!(env(&paths), vec![("ACHAJA_MCP_A_B".to_string(), "s3cret".to_string())]);
        forget(&paths, "a").unwrap();
        assert!(env(&paths).is_empty());
    }
}
