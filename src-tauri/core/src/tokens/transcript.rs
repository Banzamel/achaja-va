//! The tokens of one voice command, read from the Achaja session's transcript (the jsonl file
//! Claude Code writes in ~/.claude/projects). The Stop hook runs before Claude Code has written
//! the last answer to that file, so the hook only leaves a note and starts `Achaja.exe hook
//! tokens`, which waits for the turn's closing `turn_duration` line (it also carries the real
//! response time) and then counts. Claude Code writes one answer in several lines with the same
//! message id and the same usage, so lines are counted once per id; only lines since the command
//! was given count (a resumed session's transcript holds the earlier conversation too).

use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::ledger::{self, Entry};
use super::Tokens;
use crate::json::{now, num};
use crate::paths::Paths;
use crate::state;

pub const TURN: &str = "turn.json"; // {at}: when the current voice command was given
const PENDING: &str = "turn_done.json"; // the answered command, waiting to be counted
const CURSOR: &str = "tokens_cursor.json"; // {path, offset}: how far the transcript was read
const WAIT: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(300);
/// A turn without its start (the hook missed it) counts only the last ten minutes.
const FALLBACK_SECONDS: f64 = 600.0;

fn timestamp(line: &Value) -> f64 {
    line["timestamp"]
        .as_str()
        .and_then(|text| chrono::DateTime::parse_from_rfc3339(text).ok())
        .map(|time| time.timestamp_millis() as f64 / 1000.0)
        .unwrap_or(0.0)
}

/// Tokens per model of the assistant lines written at or after `since`.
pub fn parse(text: &str, since: f64) -> BTreeMap<String, Tokens> {
    let mut by_id: BTreeMap<String, (String, Tokens)> = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        let Ok(record) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let message = &record["message"];
        let counted = record["type"] == "assistant" && message["usage"].is_object() && timestamp(&record) >= since;
        if !counted {
            continue;
        }
        let model = message["model"].as_str().unwrap_or("unknown");
        if model.starts_with('<') {
            continue; // "<synthetic>": a message Claude Code made up locally, no model call
        }
        let id = message["id"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| format!("line{i}"));
        by_id.insert(id, (model.to_string(), Tokens::from_usage(&message["usage"])));
    }
    let mut out: BTreeMap<String, Tokens> = BTreeMap::new();
    for (model, tokens) in by_id.into_values() {
        out.entry(model).or_default().add(&tokens);
    }
    out
}

/// The bytes up to and including the turn's closing line, and its duration in ms; None while
/// the turn is not finished in the file yet.
pub fn turn_end(text: &str, since: f64) -> Option<(usize, u64)> {
    let mut end = 0;
    for line in text.split_inclusive('\n') {
        end += line.len();
        let Ok(record) = serde_json::from_str::<Value>(line.trim()) else {
            continue;
        };
        let closing = record["type"] == "system" && record["subtype"] == "turn_duration";
        if closing && timestamp(&record) >= since {
            return Some((end, record["durationMs"].as_u64().unwrap_or(0)));
        }
    }
    None
}

/// The complete lines from `offset` on, and the offset they start at.
fn read_from(path: &Path, offset: u64) -> Option<(String, u64)> {
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let start = if offset > len { 0 } else { offset };
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let end = bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map(|i| i + 1)
        .unwrap_or(0);
    Some((String::from_utf8_lossy(&bytes[..end]).into_owned(), start))
}

/// Stop hook of the Achaja session: notes the answered command and starts the counting process.
pub fn schedule(paths: &Paths, data: &Value, effort: &str, ok: bool) {
    let Some(path) = data["transcript_path"].as_str().filter(|path| !path.is_empty()) else {
        return;
    };
    let started = state::at(paths, TURN);
    let since = if started > 0.0 {
        started - 1.0
    } else {
        now() - FALLBACK_SECONDS
    };
    let ms = if started > 0.0 {
        ((now() - started) * 1000.0) as u64
    } else {
        0
    };
    let session = data["session_id"].as_str().unwrap_or("");
    state::write(
        paths,
        PENDING,
        &json!({ "path": path, "session": session, "since": since, "ms": ms, "effort": effort, "ok": ok }),
    );
    state::clear(paths, TURN);
    let _ = crate::process::spawn_self(&["hook", "tokens"], &paths.data);
}

/// The transcript from `offset` on once the turn is closed in it (or WAIT passed): the text, where
/// it starts in the file, where the turn ends in it and the turn's duration (0 when not closed).
fn wait_for_turn(path: &str, offset: u64, since: f64) -> Option<(String, u64, usize, u64)> {
    let deadline = Instant::now() + WAIT;
    loop {
        let (text, start) = read_from(Path::new(path), offset)?;
        if let Some((end, ms)) = turn_end(&text, since) {
            return Some((text, start, end, ms));
        }
        if Instant::now() >= deadline {
            let end = text.len(); // not closed in time: count what is there
            return Some((text, start, end, 0));
        }
        std::thread::sleep(POLL);
    }
}

/// `Achaja.exe hook tokens`: waits for the turn to be in the transcript, then one ledger line.
pub fn record_pending(paths: &Paths) {
    let pending = state::read(paths, PENDING);
    let Some(path) = pending["path"].as_str().map(str::to_string) else {
        return;
    };
    let since = num(&pending, "since");
    let cursor = state::read(paths, CURSOR);
    let offset = if cursor["path"].as_str() == Some(path.as_str()) {
        num(&cursor, "offset") as u64
    } else {
        0
    };
    let Some((text, start, end, ms)) = wait_for_turn(&path, offset, since) else {
        return;
    };
    state::write(paths, CURSOR, &json!({ "path": path, "offset": start + end as u64 }));
    state::clear(paths, PENDING);
    let models = parse(&text[..end], since);
    if models.is_empty() {
        return;
    }
    let ms = if ms > 0 { ms } else { num(&pending, "ms") as u64 };
    let (session, effort) = (
        pending["session"].as_str().unwrap_or("").to_string(),
        pending["effort"].as_str().unwrap_or("").to_string(),
    );
    ledger::append(
        paths,
        &Entry {
            at: now(),
            kind: "session".into(),
            session,
            models,
            ms,
            turns: 1,
            ok: pending["ok"].as_bool().unwrap_or(true),
            effort,
            ..Default::default()
        },
    );
}

#[cfg(test)]
#[path = "transcript_tests.rs"]
mod tests;
