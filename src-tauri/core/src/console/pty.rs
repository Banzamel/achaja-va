//! The Claude session's terminal on macOS: claude runs in a pseudo-terminal held by the window.
//! A thread feeds what it prints into a terminal emulator (vt100), whose screen the listener
//! reads like the Windows console's; key presses go in as the bytes a terminal sends. Nothing
//! else can reach it, so the session ends with the window (as quitting asks anyway).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};

use super::keys::terminal_bytes;
use crate::error::{AppError, Result};

/// The size of the Windows console the screen reading was written for.
const ROWS: u16 = 40;
const COLUMNS: u16 = 120;
/// Lines kept above the screen for the Terminal tab.
const SCROLLBACK: usize = 2000;
const READ_CHUNK: usize = 8192;

type Screen = Arc<Mutex<vt100::Parser>>;

struct Session {
    writer: Box<dyn Write + Send>,
    screen: Screen,
    // dropping the master would hang up on claude
    _master: Box<dyn MasterPty + Send>,
}

fn sessions() -> MutexGuard<'static, HashMap<u32, Session>> {
    static SESSIONS: OnceLock<Mutex<HashMap<u32, Session>>> = OnceLock::new();
    let map = SESSIONS.get_or_init(Default::default);
    map.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// How ended sessions ended: the exit and the last lines on their screen, for the log.
fn endings() -> MutexGuard<'static, HashMap<u32, String>> {
    static ENDINGS: OnceLock<Mutex<HashMap<u32, String>>> = OnceLock::new();
    let map = ENDINGS.get_or_init(Default::default);
    map.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Lines of the last screen kept for the log.
const LAST_LINES: usize = 15;

fn console_error(error: impl std::fmt::Display) -> AppError {
    AppError::Console(error.to_string())
}

/// Starts `program` in a new pseudo-terminal and returns its PID.
pub fn spawn(program: &Path, args: &[String], cwd: &Path, env: &[(String, String)]) -> Result<u32> {
    let size = PtySize {
        rows: ROWS,
        cols: COLUMNS,
        pixel_width: 0,
        pixel_height: 0,
    };
    let pair = native_pty_system().openpty(size).map_err(console_error)?;
    let mut command = CommandBuilder::new(program);
    command.args(args);
    command.cwd(cwd);
    command.env_clear();
    for (key, value) in env {
        command.env(key, value);
    }
    command.env("TERM", "xterm-256color");
    let mut child = pair.slave.spawn_command(command).map_err(console_error)?;
    drop(pair.slave);
    let pid = child
        .process_id()
        .ok_or_else(|| console_error("the session has no PID"))?;
    let reader = pair.master.try_clone_reader().map_err(console_error)?;
    let writer = pair.master.take_writer().map_err(console_error)?;
    let screen: Screen = Arc::new(Mutex::new(vt100::Parser::new(ROWS, COLUMNS, SCROLLBACK)));
    sessions().insert(
        pid,
        Session {
            writer,
            screen: screen.clone(),
            _master: pair.master,
        },
    );
    std::thread::spawn(move || {
        follow(reader, &screen);
        let exit = child
            .wait()
            .map(|status| format!("exit code {}", status.exit_code()))
            .unwrap_or_else(|error| error.to_string());
        sessions().remove(&pid);
        let last = screen
            .lock()
            .map(|mut parser| lines(&mut parser, 0))
            .unwrap_or_default();
        endings().insert(pid, describe_end(&exit, &last));
    });
    Ok(pid)
}

/// Feeds the terminal's output into the emulator until claude ends.
fn follow(mut reader: Box<dyn Read + Send>, screen: &Screen) {
    let mut buffer = [0u8; READ_CHUNK];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(read) => {
                if let Ok(mut parser) = screen.lock() {
                    parser.process(&buffer[..read]);
                }
            }
        }
    }
}

/// "exit code 1" and the non-empty lines at the bottom of the screen.
fn describe_end(exit: &str, last: &[String]) -> String {
    let shown: Vec<&str> = last
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    let tail = &shown[shown.len().saturating_sub(LAST_LINES)..];
    format!("{exit}; last screen:\n{}", tail.join("\n"))
}

/// How the session of `pid` ended (macOS keeps its last screen for the log). Asked right after
/// the PID went away, it waits a moment for the terminal's thread to note it.
pub fn ending(pid: u32) -> Option<String> {
    const POLLS: usize = 10;
    const POLL: std::time::Duration = std::time::Duration::from_millis(100);
    for _ in 0..POLLS {
        if let Some(ending) = endings().get(&pid) {
            return Some(ending.clone());
        }
        std::thread::sleep(POLL);
    }
    None
}

/// True when this window holds the session's terminal (a claude left from a crashed window
/// cannot be reached).
pub fn reachable(pid: u32) -> bool {
    sessions().contains_key(&pid)
}

pub fn write_keys(pid: u32, keys: &[String]) -> Result<()> {
    let bytes = terminal_bytes(keys);
    let mut sessions = sessions();
    let session = sessions
        .get_mut(&pid)
        .ok_or_else(|| console_error(format!("no terminal of PID {pid}")))?;
    session.writer.write_all(&bytes)?;
    session.writer.flush()?;
    Ok(())
}

/// The visible lines of the terminal, plus `history` lines above them.
pub fn read_screen(pid: u32, history: i16) -> Result<Vec<String>> {
    let screen = sessions()
        .get(&pid)
        .map(|session| session.screen.clone())
        .ok_or_else(|| console_error(format!("no terminal of PID {pid}")))?;
    let mut parser = screen.lock().map_err(|_| console_error("terminal lock poisoned"))?;
    Ok(lines(&mut parser, usize::try_from(history).unwrap_or(0)))
}

/// The history first (the top line of each view scrolled back 1..=history, oldest first), then
/// the screen. Lines that are not there (a short history) are left out.
fn lines(parser: &mut vt100::Parser, history: usize) -> Vec<String> {
    let mut out = Vec::new();
    for back in (1..=history).rev() {
        parser.screen_mut().set_scrollback(back);
        if parser.screen().scrollback() == back {
            out.extend(parser.screen().rows(0, COLUMNS).next());
        }
    }
    parser.screen_mut().set_scrollback(0);
    out.extend(parser.screen().rows(0, COLUMNS));
    out.iter().map(|line| line.trim_end().to_string()).collect()
}

/// There is no console window to show on macOS; the Terminal tab shows the session.
pub fn set_visible(_pid: u32, _visible: bool) -> bool {
    false
}

pub fn is_visible(_pid: u32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_comes_before_the_screen() {
        let mut parser = vt100::Parser::new(3, COLUMNS, SCROLLBACK);
        parser.process(b"one\r\ntwo\r\nthree\r\nfour\r\nfive");
        assert_eq!(lines(&mut parser, 0), ["three", "four", "five"]);
        assert_eq!(lines(&mut parser, 5), ["one", "two", "three", "four", "five"]);
    }

    #[test]
    fn a_program_in_the_terminal_is_read_and_typed_into() {
        let dir = std::env::temp_dir();
        let pid = spawn(Path::new("cat"), &[], &dir, &[("PATH".into(), "/usr/bin:/bin".into())]).unwrap();
        assert!(reachable(pid));
        write_keys(pid, &["text:hello".into(), "enter".into()]).unwrap();
        let mut seen = false;
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            if read_screen(pid, 0).unwrap().iter().any(|line| line == "hello") {
                seen = true;
                break;
            }
        }
        assert!(seen);
        crate::process::kill_tree(pid);
        assert!(ending(pid).is_some_and(|ending| ending.contains("hello")));
    }
}
