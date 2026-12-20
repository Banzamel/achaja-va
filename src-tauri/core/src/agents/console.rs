//! Talking to an agent directly: its conversation opened in a visible terminal in the project's
//! folder (`claude --resume <id>`), where the user types to it as to any Claude Code session.

use std::path::Path;
use std::process::Command;

use crate::error::{AppError, Result};
use crate::process::find_claude;

/// The terminal's window title, so it can be told apart from Achaja's own session.
#[cfg(windows)]
fn title(name: &str) -> String {
    format!("Agent: {name}")
}

#[cfg(windows)]
fn terminal(name: &str, folder: &Path, claude: &Path, session: Option<&str>) -> Command {
    let mut command = Command::new("cmd");
    command.args(["/c", "start", &title(name), "/D"]).arg(folder);
    command.args(["cmd", "/k"]).arg(claude);
    if let Some(id) = session {
        command.args(["--resume", id]);
    }
    command
}

#[cfg(not(windows))]
fn terminal(_name: &str, folder: &Path, claude: &Path, session: Option<&str>) -> Command {
    let quote = |text: &str| format!("'{}'", text.replace('\'', r"'\''"));
    let resume = session.map(|id| format!(" --resume {}", quote(id))).unwrap_or_default();
    let line = format!(
        "cd {} && {}{resume}",
        quote(&folder.to_string_lossy()),
        quote(&claude.to_string_lossy())
    );
    let script = format!(
        "tell application \"Terminal\" to do script \"{}\"",
        line.replace('"', "\\\"")
    );
    let mut command = Command::new("osascript");
    command.args(["-e", &script, "-e", "tell application \"Terminal\" to activate"]);
    command
}

pub fn open(name: &str, folder: &Path, session: Option<&str>) -> Result<()> {
    let claude = find_claude().ok_or_else(|| AppError::msg("Nie znaleziono 'claude' w PATH."))?;
    terminal(name, folder, &claude, session).spawn()?;
    Ok(())
}
