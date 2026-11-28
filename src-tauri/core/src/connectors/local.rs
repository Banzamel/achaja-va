//! The user's own MCP servers in the workspace's .mcp.json, edited from the Integrations page:
//! http / sse (an address and headers) or stdio (a command, arguments, environment). Keys the
//! form does not know are kept; secrets go through secrets.rs. Whether the session loads a
//! server is .claude\settings.local.json's enabledMcpjsonServers / disabledMcpjsonServers.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::secrets;
use crate::error::{AppError, Result};
use crate::json::{read_value, write_json, write_text};
use crate::paths::Paths;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Pair {
    pub key: String,
    /// Empty for a saved secret (it never goes to the window); empty on save keeps it.
    pub value: String,
    pub secret: bool,
    #[serde(default)]
    pub has_value: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LocalServer {
    pub name: String,
    /// "http", "sse" or "stdio".
    pub kind: String,
    pub url: String,
    pub command: String,
    pub args: Vec<String>,
    pub headers: Vec<Pair>,
    pub env: Vec<Pair>,
    pub enabled: bool,
}

fn servers(mcp: &Value) -> Map<String, Value> {
    mcp["mcpServers"].as_object().cloned().unwrap_or_default()
}

fn local_file(paths: &Paths) -> std::path::PathBuf {
    paths.claude_dir().join("settings.local.json")
}

fn names(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn pairs(paths: &Paths, value: &Value) -> Vec<Pair> {
    let map = value.as_object().cloned().unwrap_or_default();
    map.into_iter()
        .map(|(key, raw)| {
            let text = raw.as_str().unwrap_or("").to_string();
            match secrets::reference(&text) {
                Some(var) => Pair {
                    has_value: secrets::has(paths, var),
                    key,
                    value: String::new(),
                    secret: true,
                },
                None => Pair {
                    key,
                    value: text,
                    secret: false,
                    has_value: false,
                },
            }
        })
        .collect()
}

pub fn list(paths: &Paths) -> Vec<LocalServer> {
    let local = read_value(&local_file(paths));
    let (on, off) = (
        names(&local, "enabledMcpjsonServers"),
        names(&local, "disabledMcpjsonServers"),
    );
    let all = local["enableAllProjectMcpServers"].as_bool().unwrap_or(false);
    servers(&read_value(&paths.mcp()))
        .into_iter()
        .map(|(name, server)| {
            let str_of = |field: &str| server[field].as_str().unwrap_or("").to_string();
            let kind = Some(str_of("type")).filter(|t| !t.is_empty()).unwrap_or_else(|| {
                if server["command"].is_string() {
                    "stdio".into()
                } else {
                    "http".into()
                }
            });
            let args = server["args"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                .unwrap_or_default();
            let enabled = !off.contains(&name) && (all || on.contains(&name));
            LocalServer {
                kind,
                url: str_of("url"),
                command: str_of("command"),
                args,
                headers: pairs(paths, &server["headers"]),
                env: pairs(paths, &server["env"]),
                enabled,
                name,
            }
        })
        .collect()
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn store_pairs(paths: &Paths, server: &str, list: &[Pair]) -> Result<Value> {
    let mut out = Map::new();
    for pair in list.iter().filter(|pair| !pair.key.trim().is_empty()) {
        let key = pair.key.trim();
        let value = if pair.secret {
            let var = secrets::var(server, key);
            if !pair.value.is_empty() {
                secrets::set(paths, &var, &pair.value)?;
            }
            format!("${{{var}}}")
        } else {
            pair.value.clone()
        };
        out.insert(key.to_string(), json!(value));
    }
    Ok(Value::Object(out))
}

fn write_switch(paths: &Paths, name: &str, enabled: Option<bool>) -> Result<()> {
    let mut local = read_value(&local_file(paths));
    if !local.is_object() {
        local = json!({});
    }
    for (key, keep) in [
        ("enabledMcpjsonServers", enabled == Some(true)),
        ("disabledMcpjsonServers", enabled == Some(false)),
    ] {
        let mut list = names(&local, key);
        list.retain(|n| n != name);
        if keep {
            list.push(name.to_string());
            list.sort();
        }
        local[key] = json!(list);
    }
    write_json(&local_file(paths), &local)
}

/// How the server is reached: a command with arguments and environment (stdio), or an address
/// with headers (http/sse). Secret values go to the secrets store, the entry only names them.
fn fill_connection(paths: &Paths, name: &str, server: &LocalServer, entry: &mut Map<String, Value>) -> Result<()> {
    if server.kind == "stdio" {
        if server.command.trim().is_empty() {
            return Err(AppError::msg("Podaj polecenie serwera."));
        }
        let args: Vec<&str> = server.args.iter().map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
        entry.insert("type".into(), json!("stdio"));
        entry.insert("command".into(), json!(server.command.trim()));
        entry.insert("args".into(), json!(args));
        entry.insert("env".into(), store_pairs(paths, name, &server.env)?);
        return Ok(());
    }
    if !server.url.trim().starts_with("http") {
        return Err(AppError::msg("Podaj adres serwera (http:// lub https://)."));
    }
    let transport = if server.kind == "sse" { "sse" } else { "http" };
    entry.insert("type".into(), json!(transport));
    entry.insert("url".into(), json!(server.url.trim()));
    entry.insert("headers".into(), store_pairs(paths, name, &server.headers)?);
    Ok(())
}

/// Adds or changes a server (`old` = its previous name when renamed).
pub fn save(paths: &Paths, server: &LocalServer, old: Option<&str>) -> Result<()> {
    let name = server.name.trim();
    if !valid_name(name) {
        return Err(AppError::msg("Nazwa serwera: litery, cyfry, - i _ (bez spacji)."));
    }
    let mut mcp = read_value(&paths.mcp());
    let mut all = servers(&mcp);
    let previous = old
        .filter(|old_name| *old_name != name)
        .and_then(|old_name| all.remove(old_name))
        .or_else(|| all.get(name).cloned());
    let mut entry = previous
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();
    for key in ["type", "url", "headers", "command", "args", "env"] {
        entry.remove(key);
    }
    fill_connection(paths, name, server, &mut entry)?;
    all.insert(name.to_string(), Value::Object(entry));
    if !mcp.is_object() {
        mcp = json!({});
    }
    mcp["mcpServers"] = Value::Object(all);
    write_text(&paths.mcp(), &(serde_json::to_string_pretty(&mcp)? + "\n"))?;
    if let Some(old_name) = old.filter(|old_name| *old_name != name) {
        write_switch(paths, old_name, None)?;
        secrets::forget(paths, old_name)?;
    }
    write_switch(paths, name, Some(server.enabled))
}

pub fn remove(paths: &Paths, name: &str) -> Result<()> {
    let mut mcp = read_value(&paths.mcp());
    let mut all = servers(&mcp);
    all.remove(name);
    mcp["mcpServers"] = Value::Object(all);
    write_text(&paths.mcp(), &(serde_json::to_string_pretty(&mcp)? + "\n"))?;
    write_switch(paths, name, None)?;
    secrets::forget(paths, name)
}

pub fn set_enabled(paths: &Paths, name: &str, enabled: bool) -> Result<()> {
    write_switch(paths, name, Some(enabled))
}
