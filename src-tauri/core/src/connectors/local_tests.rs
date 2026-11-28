//! The .mcp.json editor: other servers and unknown keys survive, secrets stay out of the file
//! and out of the window, renaming and removing clean up the switches.

use serde_json::json;

use super::local::{list, remove, save, LocalServer, Pair};
use crate::json::{read_value, write_text};
use crate::paths::Paths;

fn paths() -> (tempfile::TempDir, Paths) {
    let dir = tempfile::tempdir().unwrap();
    let p = Paths::at(dir.path(), dir.path());
    (dir, p)
}

fn http(name: &str) -> LocalServer {
    LocalServer {
        name: name.into(),
        kind: "http".into(),
        url: "https://mcp.example/api".into(),
        headers: vec![Pair {
            key: "X-Api-Key".into(),
            value: "k-123".into(),
            secret: true,
            has_value: false,
        }],
        enabled: true,
        ..LocalServer::default()
    }
}

#[test]
fn keeps_other_servers_and_hides_secrets() {
    let (_d, p) = paths();
    write_text(&p.mcp(), r#"{"mcpServers": {"home-assistant": {"type": "http", "url": "http://ha/api/mcp", "headers": {"Authorization": "Bearer ${HA_TOKEN}"}, "timeout": 5}}}"#).unwrap();
    save(&p, &http("tools"), None).unwrap();
    let raw = read_value(&p.mcp());
    assert_eq!(raw["mcpServers"]["home-assistant"]["timeout"], 5);
    assert_eq!(
        raw["mcpServers"]["tools"]["headers"]["X-Api-Key"],
        "${ACHAJA_MCP_TOOLS_X_API_KEY}"
    );
    assert!(!std::fs::read_to_string(p.mcp()).unwrap().contains("k-123"));
    let servers = list(&p);
    let tools = servers.iter().find(|s| s.name == "tools").unwrap();
    assert!(
        tools.enabled && tools.headers[0].secret && tools.headers[0].has_value && tools.headers[0].value.is_empty()
    );
    let ha = servers.iter().find(|s| s.name == "home-assistant").unwrap();
    assert_eq!(ha.headers[0].value, "Bearer ${HA_TOKEN}");
    assert!(!ha.enabled, "not in enabledMcpjsonServers");
}

#[test]
fn empty_secret_keeps_the_saved_one_and_rename_moves_switches() {
    let (_d, p) = paths();
    save(&p, &http("a"), None).unwrap();
    let mut s = http("b");
    s.headers[0].value.clear();
    save(&p, &s, Some("a")).unwrap();
    let local = read_value(&p.claude_dir().join("settings.local.json"));
    assert_eq!(local["enabledMcpjsonServers"], json!(["b"]));
    assert!(read_value(&p.mcp())["mcpServers"].get("a").is_none());
    remove(&p, "b").unwrap();
    assert!(list(&p).is_empty());
}

#[test]
fn refuses_bad_names_and_missing_targets() {
    let (_d, p) = paths();
    assert!(save(&p, &http("with space"), None).is_err());
    let mut s = http("x");
    s.url = "ftp://nope".into();
    assert!(save(&p, &s, None).is_err());
    s.kind = "stdio".into();
    assert!(save(&p, &s, None).is_err());
    s.command = "npx".into();
    s.args = vec!["-y".into(), "some-mcp".into()];
    assert!(save(&p, &s, None).is_ok());
    assert_eq!(list(&p)[0].args, vec!["-y", "some-mcp"]);
}
