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

fn names(v: &Value, key: &str) -> Vec<String> {
    v[key]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn pairs(paths: &Paths, v: &Value) -> Vec<Pair> {
    let map = v.as_object().cloned().unwrap_or_default();
    map.into_iter()
        .map(|(key, val)| {
            let val = val.as_str().unwrap_or("").to_string();
            match secrets::reference(&val) {
                Some(var) => Pair {
                    has_value: secrets::has(paths, var),
                    key,
                    value: String::new(),
                    secret: true,
                },
                None => Pair {
                    key,
                    value: val,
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
        .map(|(name, s)| {
            let str_of = |k: &str| s[k].as_str().unwrap_or("").to_string();
            let kind = Some(str_of("type")).filter(|t| !t.is_empty()).unwrap_or_else(|| {
                if s["command"].is_string() {
                    "stdio".into()
                } else {
                    "http".into()
                }
            });
            let args = s["args"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                .unwrap_or_default();
            let enabled = !off.contains(&name) && (all || on.contains(&name));
            LocalServer {
                kind,
                url: str_of("url"),
                command: str_of("command"),
                args,
                headers: pairs(paths, &s["headers"]),
                env: pairs(paths, &s["env"]),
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
    for p in list.iter().filter(|p| !p.key.trim().is_empty()) {
        let key = p.key.trim();
        let value = if p.secret {
            let var = secrets::var(server, key);
            if !p.value.is_empty() {
                secrets::set(paths, &var, &p.value)?;
            }
            format!("${{{var}}}")
        } else {
            p.value.clone()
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

/// Adds or changes a server (`old` = its previous name when renamed).
pub fn save(paths: &Paths, s: &LocalServer, old: Option<&str>) -> Result<()> {
    let name = s.name.trim();
    if !valid_name(name) {
        return Err(AppError::msg("Nazwa serwera: litery, cyfry, - i _ (bez spacji)."));
    }
    let mut mcp = read_value(&paths.mcp());
    let mut all = servers(&mcp);
    let previous = old
        .filter(|o| *o != name)
        .and_then(|o| all.remove(o))
        .or_else(|| all.get(name).cloned());
    let mut entry = previous.and_then(|v| v.as_object().cloned()).unwrap_or_default();
    for k in ["type", "url", "headers", "command", "args", "env"] {
        entry.remove(k);
    }
    if s.kind == "stdio" {
        if s.command.trim().is_empty() {
            return Err(AppError::msg("Podaj polecenie serwera."));
        }
        entry.insert("type".into(), json!("stdio"));
        entry.insert("command".into(), json!(s.command.trim()));
        entry.insert(
            "args".into(),
            json!(s
                .args
                .iter()
                .map(|a| a.trim())
                .filter(|a| !a.is_empty())
                .collect::<Vec<_>>()),
        );
        entry.insert("env".into(), store_pairs(paths, name, &s.env)?);
    } else {
        if !s.url.trim().starts_with("http") {
            return Err(AppError::msg("Podaj adres serwera (http:// lub https://)."));
        }
        entry.insert("type".into(), json!(if s.kind == "sse" { "sse" } else { "http" }));
        entry.insert("url".into(), json!(s.url.trim()));
        entry.insert("headers".into(), store_pairs(paths, name, &s.headers)?);
    }
    all.insert(name.to_string(), Value::Object(entry));
    if !mcp.is_object() {
        mcp = json!({});
    }
    mcp["mcpServers"] = Value::Object(all);
    write_text(&paths.mcp(), &(serde_json::to_string_pretty(&mcp)? + "\n"))?;
    if let Some(o) = old.filter(|o| *o != name) {
        write_switch(paths, o, None)?;
        secrets::forget(paths, o)?;
    }
    write_switch(paths, name, Some(s.enabled))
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
