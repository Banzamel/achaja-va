//! Switching a claude.ai connector off for Achaja only: Claude Code keeps the servers a folder has
//! turned off in ~/.claude.json, projects[<folder>].disabledMcpServers (what its /mcp dialog
//! writes). The connector stays on the Claude account - removing it for good is done on claude.ai.
//! A copy of the file is kept next to it before every change, as for the folder trust.

use std::path::Path;

use serde_json::{json, Value};

use crate::claude::trust::global_config;
use crate::error::Result;
use crate::json::{read_text, write_text};

fn key(folder: &Path) -> String {
    folder.to_string_lossy().replace('\\', "/")
}

fn read(path: &Path) -> Option<Value> {
    match read_text(path) {
        Some(text) => serde_json::from_str(&text).ok(), // a file we cannot read is left alone
        None => Some(json!({})),
    }
}

/// The servers switched off in this folder.
pub fn disabled(folder: &Path) -> Vec<String> {
    read(&global_config())
        .map(|config| {
            config["projects"][key(folder)]["disabledMcpServers"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

pub fn set_in(path: &Path, folder: &Path, server: &str, off: bool) -> Result<()> {
    let Some(mut data) = read(path) else { return Ok(()) };
    let project = key(folder);
    if !data["projects"].is_object() {
        data["projects"] = json!({});
    }
    if !data["projects"][&project].is_object() {
        data["projects"][&project] = json!({});
    }
    let mut list: Vec<String> = data["projects"][&project]["disabledMcpServers"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    list.retain(|name| name != server);
    if off {
        list.push(server.to_string());
    }
    data["projects"][&project]["disabledMcpServers"] = json!(list);
    if path.exists() {
        let _ = std::fs::copy(path, path.with_extension("json.achaja-backup"));
    }
    write_text(path, &serde_json::to_string_pretty(&data)?)
}

/// On or off in Achaja's session (takes effect in a new session).
pub fn set(folder: &Path, server: &str, off: bool) -> Result<()> {
    set_in(&global_config(), folder, server, off)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_and_on_again_keeping_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(".claude.json");
        std::fs::write(
            &file,
            r#"{"projects": {"P:/Achaja/data": {"hasTrustDialogAccepted": true}}, "other": 1}"#,
        )
        .unwrap();
        let folder = Path::new(r"P:\Achaja\data");
        set_in(&file, folder, "claude.ai Slack", true).unwrap();
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(
            saved["projects"]["P:/Achaja/data"]["disabledMcpServers"],
            json!(["claude.ai Slack"])
        );
        assert_eq!(saved["projects"]["P:/Achaja/data"]["hasTrustDialogAccepted"], true);
        assert_eq!(saved["other"], 1);
        set_in(&file, folder, "claude.ai Slack", false).unwrap();
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(saved["projects"]["P:/Achaja/data"]["disabledMcpServers"], json!([]));
        assert!(file.with_extension("json.achaja-backup").exists());
    }
}
