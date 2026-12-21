//! Tidying Claude Code's records: deleting a session, all sessions of a project, or everything
//! older than N days (sessions, debug logs, shell snapshots, todo lists, file history). Only
//! Claude Code's own files in ~/.claude, never project files; never an active session or
//! Achaja's current conversation.

use std::path::{Path, PathBuf};

use super::sessions::{projects, projects_dir, sessions, size_of, Session};
use super::trust::claude_home;
use crate::error::{AppError, Result};
use crate::json::{mtime, now, read_value, write_json};
use crate::paths::Paths;

const DAY_SECONDS: f64 = 86_400.0;
const CLEAN_DIRS: &[&str] = &["debug", "shell-snapshots", "todos", "file-history"];

fn remove(path: &Path) {
    if path.is_dir() {
        let _ = std::fs::remove_dir_all(path);
    } else {
        let _ = std::fs::remove_file(path);
    }
}

/// [(name, size)] of the folders in ~/.claude, largest first (without the credentials).
pub fn storage() -> Vec<(String, u64)> {
    let mut rows: Vec<(String, u64)> = std::fs::read_dir(claude_home())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_name() != ".credentials.json")
        .map(|entry| (entry.file_name().to_string_lossy().into_owned(), size_of(&entry.path())))
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    rows
}

/// Everything Claude Code keeps about one session.
fn session_files(project_id: &str, session_id: &str) -> Vec<PathBuf> {
    let home = claude_home();
    let mut paths = vec![
        projects_dir().join(project_id).join(format!("{session_id}.jsonl")),
        projects_dir().join(project_id).join(session_id),
        home.join("file-history").join(session_id),
        home.join("session-env").join(session_id),
    ];
    paths.extend(
        std::fs::read_dir(home.join("todos"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().starts_with(session_id))
            .map(|entry| entry.path()),
    );
    paths.into_iter().filter(|path| path.exists()).collect()
}

/// An agent whose session is deleted starts a new conversation instead of resuming it.
fn forget_agent(paths: &Paths, session_id: &str) {
    let file = paths.agents().join("sessions.json");
    let mut data = read_value(&file);
    if let Some(map) = data.as_object_mut() {
        let before = map.len();
        map.retain(|_, agent_session| agent_session.as_str() != Some(session_id));
        if map.len() != before {
            let _ = write_json(&file, &data);
        }
    }
}

fn delete_known(paths: &Paths, project_id: &str, session: &Session, force: bool) -> Result<u64> {
    if session.current {
        return Err(AppError::msg("To biezaca rozmowa Achai - nie usuwam jej."));
    }
    if session.active && !force {
        return Err(AppError::msg(
            "Ta sesja wlasnie pracuje (zapis w ostatnich 2 minutach) - nie usuwam jej.",
        ));
    }
    let mut freed = 0;
    for file in session_files(project_id, &session.id) {
        freed += size_of(&file);
        remove(&file);
    }
    forget_agent(paths, &session.id);
    Ok(freed)
}

pub fn delete_session(paths: &Paths, project_id: &str, session_id: &str) -> Result<u64> {
    let list = sessions(paths, project_id);
    let session = list
        .iter()
        .find(|session| session.id == session_id)
        .ok_or_else(|| AppError::msg(format!("Nie ma sesji {session_id} w projekcie {project_id}.")))?;
    delete_known(paths, project_id, session, false)
}

/// What deleting a whole project did: the bytes freed and how many sessions stayed because they
/// are in use (Achaja's current conversation, a session writing right now).
pub struct ProjectDeleted {
    pub freed: u64,
    pub kept: usize,
}

/// Deletes as much of a project as it can: every session not in use, and the folder itself only
/// when nothing stayed. A session in use never stops the others from going.
pub fn delete_project(paths: &Paths, project_id: &str) -> ProjectDeleted {
    let mut out = ProjectDeleted { freed: 0, kept: 0 };
    for session in sessions(paths, project_id) {
        match delete_known(paths, project_id, &session, false) {
            Ok(freed) => out.freed += freed,
            Err(_) => out.kept += 1,
        }
    }
    if out.kept == 0 {
        let dir = projects_dir().join(project_id);
        out.freed += size_of(&dir);
        remove(&dir);
    }
    out
}

/// (sessions, other files, bytes) older than `days`; deleted only with `apply`.
pub fn clean(paths: &Paths, days: u64, apply: bool) -> (usize, usize, u64) {
    let limit = now() - days as f64 * DAY_SECONDS;
    let (session_count, session_bytes) = clean_sessions(paths, limit, apply);
    let (file_count, file_bytes) = clean_folders(limit, apply);
    (session_count, file_count, session_bytes + file_bytes)
}

/// Old sessions of every project, then the project folders they leave empty.
fn clean_sessions(paths: &Paths, limit: f64, apply: bool) -> (usize, u64) {
    let (mut count, mut freed) = (0, 0);
    for project in projects() {
        for session in sessions(paths, &project.id) {
            if session.mtime >= limit || session.current || session.active {
                continue;
            }
            count += 1;
            freed += session.size;
            if apply {
                let _ = delete_known(paths, &project.id, &session, false);
            }
        }
        let dir = projects_dir().join(&project.id);
        let empty = std::fs::read_dir(&dir)
            .map(|mut entries| entries.next().is_none())
            .unwrap_or(false);
        if apply && empty {
            let _ = std::fs::remove_dir(&dir);
        }
    }
    (count, freed)
}

/// Old debug logs, shell snapshots, todo lists and file history.
fn clean_folders(limit: f64, apply: bool) -> (usize, u64) {
    let (mut count, mut freed) = (0, 0);
    for name in CLEAN_DIRS {
        let entries = std::fs::read_dir(claude_home().join(name))
            .into_iter()
            .flatten()
            .flatten();
        for entry in entries {
            let path = entry.path();
            if mtime(&path) >= limit {
                continue;
            }
            count += 1;
            freed += size_of(&path);
            if apply {
                remove(&path);
            }
        }
    }
    (count, freed)
}
