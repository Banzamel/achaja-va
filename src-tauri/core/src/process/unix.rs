//! Processes on macOS (and Linux, where the core's tests run): signals instead of taskkill, `ps`
//! for names and children, a file lock for one running instance, and the PATH of the user's
//! login shell, which an app started from the Dock or Finder does not get.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long a stopped process gets to end on its own before it is killed.
const KILL_GRACE: Duration = Duration::from_millis(1500);
const KILL_POLL: Duration = Duration::from_millis(50);
/// A login shell that does not answer in this time (a prompt in .zshrc) is given up on.
const SHELL_WAIT: Duration = Duration::from_secs(5);
const PATH_MARK: &str = "__ACHAJA_PATH__";
/// Where claude, node and Homebrew usually live, for when the shell does not tell.
const USUAL_DIRS: &[&str] = &[
    "~/.local/bin",
    "~/.claude/local",
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "~/.npm-global/bin",
    "~/.bun/bin",
];

/// An app started from the Dock has PATH=/usr/bin:/bin:/usr/sbin:/sbin, without claude. The
/// window takes the PATH of the user's login shell before it starts anything, so the Claude
/// session and everything it starts see the same programs as in Terminal.
pub fn adopt_login_path() {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut dirs: Vec<String> = Vec::new();
    let found = login_shell_path().unwrap_or_default();
    let current = std::env::var("PATH").unwrap_or_default();
    let usual = USUAL_DIRS.iter().map(|dir| dir.replacen('~', &home, 1));
    for dir in found
        .split(':')
        .chain(current.split(':'))
        .map(str::to_string)
        .chain(usual)
    {
        if !dir.is_empty() && !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    std::env::set_var("PATH", dirs.join(":"));
}

fn login_shell_path() -> Option<String> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
    let script = format!("printf '\\n{PATH_MARK}%s\\n' \"$PATH\"");
    let child = Command::new(shell)
        .args(["-ilc", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let pid = child.id();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let Ok(Ok(output)) = rx.recv_timeout(SHELL_WAIT) else {
        signal(pid, libc::SIGKILL);
        return None;
    };
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.lines()
        .find_map(|line| line.strip_prefix(PATH_MARK))
        .map(str::to_string)
}

fn signal(pid: u32, signal: libc::c_int) {
    if let Ok(pid) = libc::pid_t::try_from(pid) {
        // SAFETY: a plain system call with a number; a gone process only gives an error.
        unsafe { libc::kill(pid, signal) };
    }
}

pub fn pid_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid == 0 {
        return false;
    }
    // SAFETY: signal 0 only asks whether the process exists.
    let result = unsafe { libc::kill(pid, 0) };
    result == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// The child PIDs of `root`, its grandchildren and so on, from `ps -A -o pid=,ppid=`.
fn descendants(table: &str, root: u32) -> Vec<u32> {
    let pairs: Vec<(u32, u32)> = table
        .lines()
        .filter_map(|line| {
            let mut numbers = line.split_whitespace().map(str::parse::<u32>);
            Some((numbers.next()?.ok()?, numbers.next()?.ok()?))
        })
        .collect();
    let mut found = Vec::new();
    let mut queue = vec![root];
    while let Some(parent) = queue.pop() {
        for (pid, _) in pairs.iter().filter(|(_, ppid)| *ppid == parent) {
            if !found.contains(pid) {
                found.push(*pid);
                queue.push(*pid);
            }
        }
    }
    found
}

/// Stops a process with all its children: asked first (SIGTERM), killed when still there.
pub fn kill_tree(pid: u32) {
    let table = Command::new("ps")
        .args(["-A", "-o", "pid=,ppid="])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default();
    let mut doomed = descendants(&table, pid);
    doomed.push(pid);
    doomed.iter().for_each(|pid| signal(*pid, libc::SIGTERM));
    let deadline = Instant::now() + KILL_GRACE;
    while doomed.iter().any(|pid| pid_alive(*pid)) && Instant::now() < deadline {
        std::thread::sleep(KILL_POLL);
    }
    doomed
        .iter()
        .filter(|pid| pid_alive(**pid))
        .for_each(|pid| signal(*pid, libc::SIGKILL));
}

/// The rest of Achaja compares Windows' exe names ("claude.exe", "node.exe"); here the same
/// programs get those names. Claude's native installer runs .../claude/versions/<version>.
pub fn windows_name(path: &str, own: &Path) -> String {
    let lower_name = |path: &Path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    let file = lower_name(Path::new(path));
    if file == lower_name(own) || file == "achaja" {
        "achaja.exe".into()
    } else if file == "claude" || path.contains("/claude/versions/") {
        "claude.exe".into()
    } else if file == "node" {
        "node.exe".into()
    } else {
        file
    }
}

/// The program of a process under its Windows name ("claude.exe"), None when it is gone.
pub fn process_name(pid: u32) -> Option<String> {
    if !pid_alive(pid) {
        return None;
    }
    let output = Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "comm="])
        .output()
        .ok()?;
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!path.is_empty()).then(|| windows_name(&path, &crate::paths::paths().exe))
}

/// A lock on state/<name>.lock, which the system drops when the process ends (even when it
/// crashes), so a stale file never blocks a start.
pub fn single_instance(name: &str) -> bool {
    use std::sync::Mutex;
    static HELD: Mutex<Vec<std::fs::File>> = Mutex::new(Vec::new());
    let lock = crate::paths::paths().state_file(&format!("{name}.lock"));
    let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock)
    else {
        return true; // no state folder to lock in: better a second copy than none
    };
    if file.try_lock().is_err() {
        return false;
    }
    if let Ok(mut held) = HELD.lock() {
        held.push(file);
    }
    true
}

/// A text as an AppleScript string literal.
pub fn apple_quote(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Runs an AppleScript (a notification, an alert); `wait` blocks until the user closes it.
pub fn apple_script(script: &str, wait: bool) {
    let mut command = Command::new("osascript");
    command
        .args(["-e", script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if wait {
        let _ = command.status();
    } else if let Ok(child) = command.spawn() {
        super::reap(child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_for_applescript() {
        assert_eq!(apple_quote(r#"a "b" \ c"#), r#""a \"b\" \\ c""#);
    }

    #[test]
    fn finds_the_whole_tree() {
        let table = " 10 1\n 11 10\n 12 11\n 13 1\n 14 10\n";
        let mut found = descendants(table, 10);
        found.sort();
        assert_eq!(found, vec![11, 12, 14]);
    }

    #[test]
    fn names_programs_the_windows_way() {
        let own = Path::new("/Applications/Achaja.app/Contents/MacOS/Achaja");
        assert_eq!(
            windows_name("/Applications/Achaja.app/Contents/MacOS/Achaja", own),
            "achaja.exe"
        );
        assert_eq!(
            windows_name("/Users/r/.local/share/claude/versions/2.1.3", own),
            "claude.exe"
        );
        assert_eq!(windows_name("/opt/homebrew/bin/node", own), "node.exe");
        assert_eq!(
            windows_name("/Applications/zoom.us.app/Contents/MacOS/zoom.us", own),
            "zoom.us"
        );
    }

    #[test]
    fn a_child_is_alive_until_it_ends() {
        let mut child = Command::new("sleep").arg("5").spawn().unwrap();
        let pid = child.id();
        assert!(pid_alive(pid));
        kill_tree(pid);
        let _ = child.wait();
        assert!(!pid_alive(pid));
    }
}
