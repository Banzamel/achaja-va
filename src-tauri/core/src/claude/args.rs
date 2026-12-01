//! The command line of the hidden Achaja session (claude with its name, model, effort, Chrome, remote
//! control and --continue) and Windows command-line quoting.

use std::path::Path;

use crate::config::Config;

pub fn session_args(config: &Config, resume: bool) -> Vec<String> {
    let mut args = vec![
        "--permission-mode".to_string(),
        config.str_or("agents.permission_mode", "auto"),
        "-n".into(),
        "Achaja".into(),
    ];
    let model = config.str_or("achaja.model", "");
    if !model.is_empty() {
        args.extend(["--model".into(), model]);
    }
    let effort = config.str_or("achaja.effort", "");
    if !effort.is_empty() {
        args.extend(["--effort".into(), effort]);
    }
    // Claude in Chrome, as the agents get it: a new own account has no "enabled by default" yet
    if config.bool_or("agents.chrome", true) {
        args.push("--chrome".into());
    }
    if config.bool_or("achaja.remote_control", true) {
        // the session can also be driven from the phone or claude.ai/code
        args.extend(["--remote-control".into(), "Achaja".into()]);
    }
    if resume {
        args.push("--continue".into());
    }
    args
}

/// The settings for a careful start after the session kept ending at once: without the extras an
/// organization's policy or a missing extension can refuse (Chrome, remote control).
pub fn plain(config: &Config) -> Config {
    let mut raw = config.raw.clone();
    for (section, key) in [("agents", "chrome"), ("achaja", "remote_control")] {
        if !raw.get(section).is_some_and(|value| value.is_object()) {
            raw[section] = serde_json::json!({});
        }
        raw[section][key] = serde_json::Value::Bool(false);
    }
    Config::new(raw)
}

/// One argument quoted the way the C runtime splits command lines.
pub fn quote(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '\n', '"']) {
        return arg.to_string();
    }
    let mut out = String::from("\"");
    let mut backslashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(backslashes));
                out.push(c);
                backslashes = 0;
            }
        }
    }
    out.push_str(&"\\".repeat(backslashes * 2));
    out.push('"');
    out
}

/// (application, command line) for CreateProcess; a claude.cmd from npm runs through cmd.exe.
pub fn command_line(program: &Path, args: &[String]) -> (Option<String>, String) {
    let quoted: Vec<String> = args.iter().map(|a| quote(a)).collect();
    let program_text = program.to_string_lossy().to_string();
    let extension = program
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if extension == "cmd" || extension == "bat" {
        let inner = format!("{} {}", quote(&program_text), quoted.join(" "));
        return (None, format!("cmd.exe /d /s /c \"{inner}\""));
    }
    (
        Some(program_text.clone()),
        format!("{} {}", quote(&program_text), quoted.join(" ")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_start_has_no_extras() {
        let config = Config::new(serde_json::json!({"achaja": {"model": "opus"}}));
        let args = session_args(&plain(&config), false);
        assert!(!args.contains(&"--chrome".to_string()));
        assert!(!args.contains(&"--remote-control".to_string()));
        assert!(args.contains(&"opus".to_string()));
    }

    #[test]
    fn quotes_like_the_c_runtime() {
        assert_eq!(quote("plain"), "plain");
        assert_eq!(quote("two words"), "\"two words\"");
        assert_eq!(quote(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(quote(r"C:\dir with space\"), r#""C:\dir with space\\""#);
        assert_eq!(quote(""), "\"\"");
    }

    #[test]
    fn builds_session_args() {
        let config = Config::new(serde_json::json!({"achaja": {"model": "sonnet", "effort": "low"}}));
        let args = session_args(&config, true);
        assert_eq!(args[..4], ["--permission-mode", "auto", "-n", "Achaja"]);
        assert!(args.contains(&"--remote-control".to_string()));
        assert_eq!(args.last().map(String::as_str), Some("--continue"));
    }

    #[test]
    fn npm_claude_runs_through_cmd() {
        let (app, line) = command_line(Path::new(r"C:\npm\claude.cmd"), &["-n".into(), "Achaja".into()]);
        assert!(app.is_none());
        assert!(line.starts_with("cmd.exe /d /s /c \""));
    }
}
