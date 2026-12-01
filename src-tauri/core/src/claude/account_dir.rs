//! Achaja's own Claude account (app.own_claude_account): Claude Code keeps its login and files in
//! data/claude-account (CLAUDE_CONFIG_DIR), apart from the `claude` used in a terminal. The window
//! sets it once at start; every claude, hook and helper Achaja starts inherits it, so the session,
//! agents, jobs and the connectors (Gmail, Jira, Slack...) all use the same account.

use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::error::{AppError, Result};
use crate::paths::Paths;

const FOLDER: &str = "claude-account";
const VARIABLE: &str = "CLAUDE_CONFIG_DIR";
/// Claude Code updates itself from the terminal's account only (see adopt).
const NO_UPDATES: &str = "DISABLE_AUTOUPDATER";

pub fn folder(paths: &Paths) -> PathBuf {
    paths.data.join(FOLDER)
}

pub fn wanted(config: &Config) -> bool {
    config.bool_or("app.own_claude_account", false)
}

/// True when this process runs Claude Code on Achaja's own account.
pub fn in_use(paths: &Paths) -> bool {
    std::env::var_os(VARIABLE).is_some_and(|dir| Path::new(&dir) == folder(paths))
}

/// The settings ask for the other account than this process uses (the window starts again).
pub fn changed(paths: &Paths, config: &Config) -> bool {
    wanted(config) != in_use(paths)
}

/// Before any thread starts, as changing the environment is not thread-safe. Turning the option
/// off drops only our own folder: a CLAUDE_CONFIG_DIR the user set stays.
pub fn adopt(paths: &Paths, config: &Config) {
    let own = folder(paths);
    if wanted(config) {
        let _ = std::fs::create_dir_all(&own);
        std::env::set_var(VARIABLE, &own);
        // its updater does not know how Claude Code was installed here (that is written in the
        // terminal's account) and may reinstall it the wrong way: updates stay with the terminal
        std::env::set_var(NO_UPDATES, "1");
    } else if in_use(paths) {
        std::env::remove_var(VARIABLE);
        std::env::remove_var(NO_UPDATES);
    }
}

/// Opens a real terminal with claude on Achaja's account, where the user signs in (/login) or
/// switches the account; the window's own session has no keyboard.
pub fn open_login(paths: &Paths) -> Result<()> {
    let claude = crate::process::find_claude().ok_or_else(|| AppError::msg("Nie znaleziono 'claude' w PATH."))?;
    let own = folder(paths);
    std::fs::create_dir_all(&own)?;
    login_terminal(&claude, &own)
}

#[cfg(windows)]
fn login_terminal(claude: &Path, own: &Path) -> Result<()> {
    use std::os::windows::process::CommandExt;

    use crate::process::CREATE_NEW_CONSOLE;
    // cmd /k keeps the window after claude ends, so a failed login can be read
    std::process::Command::new("cmd")
        .raw_arg(format!("/k \"\"{}\"\"", claude.display()))
        .env(VARIABLE, own)
        .current_dir(own)
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn()?;
    Ok(())
}

/// A .command file opens in Terminal by itself (no permission to control Terminal is needed);
/// Terminal does not inherit our environment, so the script sets it.
#[cfg(target_os = "macos")]
fn login_terminal(claude: &Path, own: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    const EXECUTABLE: u32 = 0o755;
    let folder = shell_quote(&own.to_string_lossy());
    let script = own.join("login.command");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\ncd {folder}\nCLAUDE_CONFIG_DIR={folder} exec {}\n",
            shell_quote(&claude.to_string_lossy())
        ),
    )?;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(EXECUTABLE))?;
    let child = std::process::Command::new("open").arg(&script).spawn()?;
    crate::process::reap(child);
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn login_terminal(_claude: &Path, _own: &Path) -> Result<()> {
    Err(AppError::msg("Logowanie z okna Achai dziala na Windows i macOS."))
}

/// 'text' for sh, with inner quotes kept.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_for_the_shell() {
        assert_eq!(shell_quote("/a b/c"), "'/a b/c'");
        assert_eq!(shell_quote("it's"), r"'it'\''s'");
    }
}
