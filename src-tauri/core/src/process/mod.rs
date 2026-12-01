//! Child processes and other programs: is a PID alive, its exe name, stopping a process tree,
//! starting Achaja's own commands without a window, and the environment of Claude Code. The
//! system calls behind them are in windows.rs and unix.rs.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::{adopt_login_path, apple_quote, apple_script, kill_tree, pid_alive, process_name, single_instance};
#[cfg(windows)]
pub use windows::{adopt_login_path, kill_tree, pid_alive, process_name, single_instance};

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const DETACHED_PROCESS: u32 = 0x0000_0008;
pub const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

/// Markers of the Claude session that started us. Inherited, CLAUDE_CODE_CHILD_SESSION and the
/// others switch off conversation saving in the claude we start (and --resume then fails).
const CLAUDE_MARKERS: &[&str] = &[
    "CLAUDECODE",
    "CLAUDE_PID",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_SESSION_ATTENDED",
    "CLAUDE_CODE_BRIDGE_SESSION_ID",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_SSE_PORT",
];

pub fn clean_env() -> Vec<(String, String)> {
    std::env::vars()
        .filter(|(key, _)| !CLAUDE_MARKERS.contains(&key.to_uppercase().as_str()))
        .collect()
}

/// A command with no console window (a hidden child of a windowless app).
pub fn hidden(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// A claude command with a clean environment (no markers of the session that started us).
pub fn claude_command(claude: &Path) -> Command {
    let mut command = hidden(claude);
    command.env_clear().envs(clean_env());
    command
}

/// Starts Achaja.exe with the arguments in the background (speech, mail watcher, jobs) and
/// returns its PID; nothing waits for it.
pub fn spawn_self(args: &[&str], cwd: &Path) -> std::io::Result<u32> {
    let exe = crate::paths::paths().exe.clone();
    #[allow(unused_mut)]
    let mut command = Command::new(exe);
    command
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
    }
    let child = command.spawn()?;
    let pid = child.id();
    reap(child);
    Ok(pid)
}

/// A child nobody waits for stays a zombie on Unix, and a zombie's PID still looks alive (the
/// mail watcher would never be started again); a thread collects its end.
pub(crate) fn reap(child: Child) {
    #[cfg(unix)]
    {
        let mut child = child;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
    #[cfg(not(unix))]
    drop(child);
}

/// Where the native installer puts claude, under the home folder.
const NATIVE_CLAUDE: &[&str] = if cfg!(windows) {
    &[".local/bin/claude.exe"]
} else {
    &[".local/bin/claude", ".claude/local/claude"]
};

/// The claude command: the native installer's when there is one (an npm install can be left
/// without its program after an update), otherwise the one from PATH (claude.cmd of npm).
pub fn find_claude() -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    home.into_iter()
        .flat_map(|home| NATIVE_CLAUDE.iter().map(move |place| home.join(place)))
        .find(|path| path.is_file())
        .or_else(|| which::which("claude").ok())
}

/// Shows a folder in Explorer or Finder.
pub fn show_folder(folder: &Path) -> std::io::Result<()> {
    let program = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(program).arg(folder).spawn().map(reap)
}

/// Opens a text file in the system's plain text editor (Notepad, TextEdit).
pub fn edit_text(file: &Path) -> std::io::Result<()> {
    let mut command = if cfg!(windows) {
        Command::new("notepad.exe")
    } else if cfg!(target_os = "macos") {
        let mut open = Command::new("open");
        open.arg("-t");
        open
    } else {
        Command::new("xdg-open")
    };
    command.arg(file).spawn().map(reap)
}
