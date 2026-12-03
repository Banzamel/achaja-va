//! The conversation shown in the window (state\chat.jsonl): one JSON line per message, written
//! by the session hooks and background jobs, read incrementally by the window. A "clear" line
//! marks a new conversation (/clear): the window starts empty from there.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::json::{append_line, now};
use crate::paths::Paths;

const FILE: &str = "chat.jsonl";
pub const CLEAR: &str = "clear";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChatLine {
    pub role: String,
    pub text: String,
    pub at: f64,
}

pub fn append(paths: &Paths, role: &str, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    let line = json!({ "role": role, "text": text, "at": now() }).to_string();
    let _ = append_line(&paths.state_file(FILE), &line);
}

/// The start of a new conversation, for the window to empty its chat.
pub fn mark_clear(paths: &Paths) {
    let line = json!({ "role": CLEAR, "text": "", "at": now() }).to_string();
    let _ = append_line(&paths.state_file(FILE), &line);
}

/// Complete lines after byte `offset`; returns them and the new offset (only whole lines count,
/// a line being written right now waits for the next read). A shorter file starts over.
pub fn read_since(paths: &Paths, offset: u64) -> (Vec<ChatLine>, u64) {
    let Ok(bytes) = std::fs::read(paths.state_file(FILE)) else {
        return (Vec::new(), 0);
    };
    let start = if (bytes.len() as u64) < offset {
        0
    } else {
        offset as usize
    };
    let rest = &bytes[start..];
    let end = rest
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map(|newline| newline + 1)
        .unwrap_or(0);
    let lines = String::from_utf8_lossy(&rest[..end])
        .lines()
        .filter_map(|line| serde_json::from_str::<ChatLine>(line).ok())
        .collect();
    (lines, (start + end) as u64)
}

/// Keeps the file short: the newest `keep` lines once it has grown past twice that.
pub fn trim(paths: &Paths, keep: usize) {
    let file = paths.state_file(FILE);
    let Ok(text) = std::fs::read_to_string(&file) else {
        return;
    };
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() > keep * 2 {
        let _ = std::fs::write(&file, lines[lines.len() - keep..].join("\n") + "\n");
    }
}

/// The last `count` messages of the current conversation (after the last /clear): the window's start.
pub fn last(paths: &Paths, count: usize) -> (Vec<ChatLine>, u64) {
    let (all, offset) = read_since(paths, 0);
    let from = all.iter().rposition(|line| line.role == CLEAR).map_or(0, |at| at + 1);
    let current = &all[from..];
    let skip = current.len().saturating_sub(count);
    (current[skip..].to_vec(), offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_whole_new_lines() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        append(&paths, "user", "  hello ");
        let (lines, offset) = read_since(&paths, 0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "hello");
        std::fs::OpenOptions::new()
            .append(true)
            .open(paths.state_file(FILE))
            .and_then(|mut file| std::io::Write::write_all(&mut file, b"{\"role\":\"assistant\""))
            .unwrap();
        let (more, next) = read_since(&paths, offset);
        assert!(more.is_empty());
        assert_eq!(next, offset);
    }

    #[test]
    fn starts_after_the_last_clear() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        append(&paths, "user", "old");
        mark_clear(&paths);
        append(&paths, "user", "new");
        let (lines, _) = last(&paths, 10);
        assert_eq!(lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>(), ["new"]);
    }
}
