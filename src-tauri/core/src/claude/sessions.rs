//! Claude Code sessions on this PC (~/.claude/projects): projects with their size and last work,
//! the sessions of a project with a title, and which one is active or Achaja's current one.

use std::collections::HashMap;
use std::io::BufRead;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use super::trust::claude_home;
use crate::json::{mtime, now, read_value};
use crate::paths::Paths;

pub const ACTIVE_SECONDS: f64 = 120.0;
/// Enough of a long session to find its title and cwd without reading megabytes.
const MAX_LINES: usize = 4000;
const TITLE_CHARS: usize = 120;

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub id: String,
    pub path: String,
    pub size: u64,
    pub sessions: usize,
    pub last: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub messages: usize,
    pub size: u64,
    pub mtime: f64,
    pub active: bool,
    pub current: bool,
    pub agent: String,
}

pub fn projects_dir() -> PathBuf {
    claude_home().join("projects")
}

pub fn size_of(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    std::fs::read_dir(path)
        .map(|entries| entries.flatten().map(|entry| size_of(&entry.path())).sum())
        .unwrap_or(0)
}

pub fn human(bytes: u64) -> String {
    let mut size = bytes as f64;
    for unit in ["B", "KB", "MB", "GB"] {
        if size < 1024.0 || unit == "GB" {
            return if unit == "B" {
                format!("{size:.0} {unit}")
            } else {
                format!("{size:.1} {unit}")
            };
        }
        size /= 1024.0;
    }
    format!("{size:.1} GB")
}

pub struct Info {
    pub title: String,
    pub cwd: String,
    pub messages: usize,
}

/// The text a user message can serve as a title with; None for empty, system-made or
/// interruption notes.
fn title_text(record: &Value) -> Option<String> {
    let text = match &record["message"]["content"] {
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join(" "),
        other => other.as_str().unwrap_or("").to_string(),
    };
    let text = crate::text::squash(&text);
    let generated = text.starts_with(['<']) || text.starts_with("[Request interrupted") || text.starts_with("Caveat:");
    if text.is_empty() || generated {
        return None;
    }
    Some(crate::text::truncate_chars(&text, TITLE_CHARS))
}

/// Title (summary or the first user message), working folder and message count of a session.
pub fn session_info(path: &Path) -> Info {
    let (mut title, mut summary, mut cwd, mut messages) = (String::new(), String::new(), String::new(), 0);
    let lines = std::fs::File::open(path)
        .map(|file| {
            std::io::BufReader::new(file)
                .lines()
                .take(MAX_LINES)
                .map_while(Result::ok)
        })
        .into_iter()
        .flatten();
    for line in lines {
        let Ok(record) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if cwd.is_empty() {
            cwd = record["cwd"].as_str().unwrap_or("").to_string();
        }
        let kind = record["type"].as_str().unwrap_or("");
        if kind == "summary" && summary.is_empty() {
            summary = record["summary"].as_str().unwrap_or("").to_string();
        }
        let meta = record["isMeta"].as_bool().unwrap_or(false);
        if (kind == "user" || kind == "assistant") && !meta {
            messages += 1;
        }
        if title.is_empty() && kind == "user" && !meta {
            title = title_text(&record).unwrap_or_default();
        }
    }
    let title = if !summary.is_empty() {
        summary
    } else if !title.is_empty() {
        title
    } else {
        "(bez tytułu)".into()
    };
    Info { title, cwd, messages }
}

fn jsonl(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.extension().is_some_and(|extension| extension == "jsonl"))
                .collect()
        })
        .unwrap_or_default()
}

fn newest(files: &[PathBuf]) -> Option<&PathBuf> {
    files.iter().max_by(|a, b| mtime(a).total_cmp(&mtime(b)))
}

fn same_folder(cwd: &str, folder: &Path) -> bool {
    let norm = |path: &str| path.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    !cwd.is_empty() && norm(cwd) == norm(&folder.to_string_lossy())
}

/// Achaja's current conversation: the newest session whose working folder is the data folder.
pub fn achaja_current(paths: &Paths) -> Option<String> {
    let mut best: Option<PathBuf> = None;
    for entry in std::fs::read_dir(projects_dir()).into_iter().flatten().flatten() {
        let files = jsonl(&entry.path());
        let Some(top) = newest(&files) else { continue };
        let newer = best.as_ref().map_or(true, |known| mtime(top) > mtime(known));
        if newer && same_folder(&session_info(top).cwd, &paths.data) {
            best = Some(top.clone());
        }
    }
    best.and_then(|path| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
}

/// Session id -> project name of Achaja's project agents.
pub fn agent_sessions(paths: &Paths) -> HashMap<String, String> {
    let saved = read_value(&paths.agents().join("sessions.json"));
    saved
        .as_object()
        .map(|map| {
            map.iter()
                .filter_map(|(name, session)| session.as_str().map(|id| (id.to_string(), name.clone())))
                .collect()
        })
        .unwrap_or_default()
}

pub fn projects() -> Vec<Project> {
    let mut out: Vec<Project> = std::fs::read_dir(projects_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| {
            let dir = entry.path();
            let files = jsonl(&dir);
            let top = newest(&files);
            let cwd = top.map(|file| session_info(file).cwd).unwrap_or_default();
            let id = entry.file_name().to_string_lossy().into_owned();
            Project {
                path: if cwd.is_empty() { id.clone() } else { cwd },
                size: size_of(&dir),
                sessions: files.len(),
                last: top.map(|file| mtime(file)).unwrap_or_else(|| mtime(&dir)),
                id,
            }
        })
        .collect();
    out.sort_by(|a, b| b.last.total_cmp(&a.last));
    out
}

pub fn sessions(paths: &Paths, project_id: &str) -> Vec<Session> {
    let dir = projects_dir().join(project_id);
    let (current, agents, now) = (achaja_current(paths), agent_sessions(paths), now());
    let mut out: Vec<Session> = jsonl(&dir)
        .iter()
        .map(|file| {
            let id = file
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default();
            let info = session_info(file);
            let extra = dir.join(&id); // subagents and tool results
            let changed = mtime(file);
            Session {
                title: info.title,
                messages: info.messages,
                size: size_of(file) + size_of(&extra),
                mtime: changed,
                active: now - changed < ACTIVE_SECONDS,
                current: current.as_deref() == Some(id.as_str()),
                agent: agents.get(&id).cloned().unwrap_or_default(),
                id,
            }
        })
        .collect();
    out.sort_by(|a, b| b.mtime.total_cmp(&a.mtime));
    out
}
