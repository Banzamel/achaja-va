//! A read-only `claude -p` over one claude.ai connector: only its reading tools allowed, every
//! writing tool and the other servers refused, no hooks, no saved session, the answer forced
//! into a JSON schema. The stream's first event lists the account's servers and tools, which
//! every run saves (inventory.rs); `ask_writing` adds single writing tools for a change the user
//! confirmed; `probe` asks for that list alone, without a model call.

use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;

use serde_json::{json, Value};

use super::inventory::{self, Inventory};
use super::scope::{allow_writing, scope_of, Part};
use crate::json::now;
use crate::paths::Paths;
use crate::process::{claude_command, find_claude, kill_tree};

const PROBE_TTL: f64 = 600.0;
/// The init event is among the first lines; past this many it is not coming.
const INIT_LINES_MAX: usize = 50;

pub struct Answer {
    pub inventory: Inventory,
    /// The schema's JSON (None when the run failed).
    pub output: Option<Value>,
    /// The final result event (tokens for the ledger).
    pub result: Value,
    /// The tools that were called.
    pub calls: Vec<Call>,
}

/// One MCP tool call of a run; not `ok` when it failed, was refused or got no answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    /// The tool's name without the server.
    pub tool: String,
    pub input: Value,
    pub ok: bool,
}

/// The tool calls of a stream-json output, in order.
pub fn parse_calls(raw: &str) -> Vec<Call> {
    let mut calls: Vec<(String, Call)> = Vec::new();
    for line in raw.lines() {
        let Ok(event) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        for block in event["message"]["content"].as_array().into_iter().flatten() {
            if block["type"] == "tool_use" {
                let name = block["name"].as_str().unwrap_or("");
                let call = Call {
                    tool: name.rsplit("__").next().unwrap_or("").to_string(),
                    input: block["input"].clone(),
                    ok: false,
                };
                calls.push((block["id"].as_str().unwrap_or("").to_string(), call));
            } else if block["type"] == "tool_result" {
                let answered = calls
                    .iter_mut()
                    .find(|(id, _)| block["tool_use_id"].as_str() == Some(id));
                if let Some((_, call)) = answered {
                    call.ok = block["is_error"] != json!(true);
                }
            }
        }
    }
    calls.into_iter().map(|(_, call)| call).collect()
}

/// The init event's servers and the final result of a stream-json output.
pub fn parse_stream(raw: &str) -> (Vec<inventory::Server>, Value) {
    let (mut servers, mut result) = (Vec::new(), Value::Null);
    for line in raw.lines() {
        let Ok(ev) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if ev["type"] == "system" && ev["subtype"] == "init" {
            servers = inventory::from_init(&ev);
        } else if ev["type"] == "result" {
            result = ev;
        }
    }
    (servers, result)
}

fn command(model: &str, system: &str, allowed: &[String], denied: &[String]) -> Option<std::process::Command> {
    let mut cmd = claude_command(&find_claude()?);
    cmd.args([
        "-p",
        "--model",
        model,
        "--tools",
        "",
        "--permission-mode",
        "dontAsk",
        "--allowedTools",
        &allowed.join(","),
        "--disallowedTools",
        &denied.join(","),
    ]);
    cmd.args([
        "--setting-sources",
        "",
        "--settings",
        "{\"disableAllHooks\": true}",
        "--no-session-persistence",
        "--output-format",
        "stream-json",
        "--verbose",
    ]);
    cmd.args(["--system-prompt", system]);
    cmd.env("ENABLE_TOOL_SEARCH", "false")
        .env("MCP_CONNECTION_NONBLOCKING", "false");
    cmd.current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    Some(cmd)
}

/// What the model is asked, and with which connector's reading tools.
pub struct Ask<'a> {
    pub model: &'a str,
    pub system: &'a str,
    pub prompt: &'a str,
    pub schema: &'a Value,
    /// The connectors whose reading tools the run gets, each optionally narrowed to some.
    pub parts: &'a [Part<'a>],
}

/// Runs the model over the connector and returns its JSON answer.
pub fn ask(paths: &Paths, request: &Ask) -> Option<Answer> {
    ask_writing(paths, request, &[])
}

/// As `ask`, with these writing tools of the request's connectors as well.
pub fn ask_writing(paths: &Paths, request: &Ask, tools: &[&str]) -> Option<Answer> {
    let known = inventory::load(paths);
    let mut scope = scope_of(&known, request.parts);
    for (key, _) in request.parts {
        allow_writing(&mut scope, &known, key, tools);
    }
    let mut claude = command(request.model, request.system, &scope.allowed, &scope.denied)?;
    claude.args(["--json-schema", &request.schema.to_string()]);
    let finished = claude
        .spawn()
        .and_then(|mut child| {
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(request.prompt.as_bytes())?;
            }
            child.wait_with_output()
        })
        .ok()?;
    let raw = String::from_utf8_lossy(&finished.stdout);
    let (servers, result) = parse_stream(&raw);
    let inventory = inventory::save(paths, servers);
    let output = (result.is_object() && result["is_error"] != json!(true))
        .then(|| result["structured_output"].clone())
        .filter(|value| !value.is_null());
    Some(Answer {
        inventory,
        output,
        result,
        calls: parse_calls(&raw),
    })
}

/// The account's servers without a model call: the init event comes before any request, and
/// the process is stopped right after it. Cached for ten minutes unless `refresh`.
pub fn probe(paths: &Paths, refresh: bool) -> Inventory {
    let cached = inventory::load(paths);
    if !refresh && now() - cached.at < PROBE_TTL {
        return cached;
    }
    let Some(mut cmd) = command("haiku", "Reply OK.", &[], &[]) else {
        return cached;
    };
    let Ok(mut child) = cmd.spawn() else { return cached };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(b"OK"); // dropped here: stdin closes
    }
    let mut servers = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout)
            .lines()
            .map_while(std::result::Result::ok)
            .take(INIT_LINES_MAX)
        {
            if line.contains("\"subtype\":\"init\"") {
                servers = parse_stream(&line).0;
                break;
            }
        }
    }
    kill_tree(child.id());
    let _ = child.wait();
    inventory::save(paths, servers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tool_calls() {
        let raw = [
            r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"1","name":"mcp__x__editJiraIssue","input":{"key":"A-1"}},{"type":"tool_use","id":"2","name":"mcp__x__getJiraIssue","input":{}},{"type":"tool_use","id":"3","name":"late","input":{}}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"1","content":"ok"},{"type":"tool_result","tool_use_id":"2","is_error":true}]}}"#,
            r#"{"type":"user","message":{"content":"text"}}"#,
        ]
        .join("\n");
        let calls = parse_calls(&raw);
        let ok: Vec<(&str, bool)> = calls.iter().map(|call| (call.tool.as_str(), call.ok)).collect();
        assert_eq!(ok, [("editJiraIssue", true), ("getJiraIssue", false), ("late", false)]);
        assert_eq!(calls[0].input["key"], "A-1");
    }

    #[test]
    fn reads_servers_and_result() {
        let raw = [
            r#"{"type":"system","subtype":"init","mcp_servers":[{"name":"claude.ai Gmail","status":"connected"},{"name":"claude.ai Google Calendar","status":"needs-auth"},{"name":"other","status":"connected"}],"tools":["mcp__claude_ai_Gmail__search_threads"]}"#,
            r#"{"type":"result","is_error":false,"structured_output":{"items":[]},"modelUsage":{}}"#,
        ]
        .join("\n");
        let (servers, result) = parse_stream(&raw);
        let inventory = Inventory { at: 1.0, servers };
        let statuses = inventory.statuses();
        assert_eq!(statuses.get("gmail").map(String::as_str), Some("connected"));
        assert_eq!(statuses.get("calendar").map(String::as_str), Some("needs-auth"));
        assert_eq!(statuses.len(), 2);
        assert_eq!(inventory.servers[0].tools, vec!["search_threads"]);
        assert_eq!(result["structured_output"]["items"], json!([]));
    }
}
