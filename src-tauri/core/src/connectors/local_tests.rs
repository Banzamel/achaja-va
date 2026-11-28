//! The .mcp.json editor: other servers and unknown keys survive, secrets stay out of the file
//! and out of the window, renaming and removing clean up the switches.

use serde_json::json;

use super::local::{list, remove, save, LocalServer, Pair};
use crate::json::{read_value, write_text};
use crate::paths::Paths;

fn paths() -> (tempfile::TempDir, Paths) {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::at(dir.path(), dir.path());
    (dir, paths)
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
    let (_dir, paths) = paths();
    write_text(&paths.mcp(), r#"{"mcpServers": {"home-assistant": {"type": "http", "url": "http://ha/api/mcp", "headers": {"Authorization": "Bearer ${HA_TOKEN}"}, "timeout": 5}}}"#).unwrap();
    save(&paths, &http("tools"), None).unwrap();
    let raw = read_value(&paths.mcp());
    assert_eq!(raw["mcpServers"]["home-assistant"]["timeout"], 5);
    assert_eq!(
        raw["mcpServers"]["tools"]["headers"]["X-Api-Key"],
        "${ACHAJA_MCP_TOOLS_X_API_KEY}"
    );
    assert!(!std::fs::read_to_string(paths.mcp()).unwrap().contains("k-123"));
    let servers = list(&paths);
    let tools = servers.iter().find(|server| server.name == "tools").unwrap();
    assert!(
        tools.enabled && tools.headers[0].secret && tools.headers[0].has_value && tools.headers[0].value.is_empty()
    );
    let ha = servers.iter().find(|server| server.name == "home-assistant").unwrap();
    assert_eq!(ha.headers[0].value, "Bearer ${HA_TOKEN}");
    assert!(!ha.enabled, "not in enabledMcpjsonServers");
}

#[test]
fn empty_secret_keeps_the_saved_one_and_rename_moves_switches() {
    let (_dir, paths) = paths();
    save(&paths, &http("a"), None).unwrap();
    let mut server = http("b");
    server.headers[0].value.clear();
    save(&paths, &server, Some("a")).unwrap();
    let local = read_value(&paths.claude_dir().join("settings.local.json"));
    assert_eq!(local["enabledMcpjsonServers"], json!(["b"]));
    assert!(read_value(&paths.mcp())["mcpServers"].get("a").is_none());
    remove(&paths, "b").unwrap();
    assert!(list(&paths).is_empty());
}

#[test]
fn refuses_bad_names_and_missing_targets() {
    let (_dir, paths) = paths();
    assert!(save(&paths, &http("with space"), None).is_err());
    let mut server = http("x");
    server.url = "ftp://nope".into();
    assert!(save(&paths, &server, None).is_err());
    server.kind = "stdio".into();
    assert!(save(&paths, &server, None).is_err());
    server.command = "npx".into();
    server.args = vec!["-y".into(), "some-mcp".into()];
    assert!(save(&paths, &server, None).is_ok());
    assert_eq!(list(&paths)[0].args, vec!["-y", "some-mcp"]);
}
