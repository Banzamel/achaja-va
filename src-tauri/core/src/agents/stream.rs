//! Reading a project agent's stream-json output: progress lines for its log, the session id to
//! resume next time, and the final result turned into the report Achaja reads.

use serde_json::Value;

use crate::text::short;

const TOOL_CHARS: usize = 160;
const DENIAL_CHARS: usize = 300;

pub enum Event {
    Session(String),
    Log(String),
    Result(Value),
    Nothing,
}

fn describe_tool(block: &Value) -> String {
    let name = block["name"].as_str().unwrap_or("");
    let input = &block["input"];
    for key in [
        "command",
        "file_path",
        "pattern",
        "path",
        "url",
        "description",
        "prompt",
    ] {
        if let Some(value) = input.get(key) {
            let text = value.as_str().map(str::to_string).unwrap_or_else(|| value.to_string());
            return format!("{name}: {}", short(&text, TOOL_CHARS));
        }
    }
    format!("{name}: {}", short(&input.to_string(), TOOL_CHARS))
}

/// One line of output -> what it means.
pub fn parse_line(line: &str) -> Vec<Event> {
    let line = line.trim();
    if line.is_empty() {
        return vec![Event::Nothing];
    }
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return vec![Event::Log(format!("  {line}"))];
    };
    match message["type"].as_str() {
        Some("system") if message["subtype"] == "init" => message["session_id"]
            .as_str()
            .map(|id| vec![Event::Session(id.to_string())])
            .unwrap_or_default(),
        Some("assistant") => message["message"]["content"]
            .as_array()
            .map(|blocks| blocks.iter().filter_map(block_event).collect())
            .unwrap_or_default(),
        Some("result") => vec![Event::Result(message)],
        _ => vec![Event::Nothing],
    }
}

/// A text block or a tool call of the agent's answer as a log line.
fn block_event(block: &Value) -> Option<Event> {
    match block["type"].as_str() {
        Some("text") => {
            let text = block["text"].as_str().unwrap_or("").trim();
            (!text.is_empty()).then(|| Event::Log(format!("\n[agent] {text}\n")))
        }
        Some("tool_use") => Some(Event::Log(format!("  > {}", describe_tool(block)))),
        _ => None,
    }
}

pub fn report(name: &str, result: &Value) -> String {
    let failed = if result["is_error"].as_bool().unwrap_or(false) {
        "True"
    } else {
        "False"
    };
    let meta = format!(
        "projekt: {name} | czas: {} s | tury: {} | blad: {failed} | koszt: {:.2} USD",
        (result["duration_ms"].as_f64().unwrap_or(0.0) / 1000.0).round(),
        result["num_turns"],
        result["total_cost_usd"].as_f64().unwrap_or(0.0)
    );
    let body = result["result"]
        .as_str()
        .filter(|text| !text.is_empty())
        .unwrap_or("(brak tekstu)");
    let mut lines = vec![
        format!("# Wynik agenta projektu {name}"),
        meta,
        String::new(),
        body.to_string(),
    ];
    if let Some(denials) = result["permission_denials"].as_array().filter(|list| !list.is_empty()) {
        lines.push(String::new());
        lines.push("## Zablokowane akcje (wymagaja zgody uzytkownika)".into());
        for denial in denials {
            lines.push(format!(
                "- {}: {}",
                denial["tool_name"].as_str().unwrap_or(""),
                short(&denial["tool_input"].to_string(), DENIAL_CHARS)
            ));
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_progress_and_report() {
        let events = parse_line(
            r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"npm test"}}]}}"#,
        );
        assert!(matches!(&events[0], Event::Log(line) if line == "  > Bash: npm test"));
        let events = parse_line(r#"{"type":"system","subtype":"init","session_id":"abc"}"#);
        assert!(matches!(&events[0], Event::Session(id) if id == "abc"));
        let result = serde_json::json!({"result": "Gotowe.", "num_turns": 3, "duration_ms": 61000, "permission_denials": [{"tool_name": "Bash", "tool_input": {"command": "git push"}}]});
        let text = report("shop", &result);
        assert!(text.contains("czas: 61 s") && text.contains("Zablokowane akcje") && text.contains("Gotowe."));
    }
}
