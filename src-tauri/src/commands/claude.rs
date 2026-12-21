//! The Claude tab: the account, plan usage, token statistics, sessions on this PC and tidying them. Deleting is
//! the user's own click confirmed in the window, so it does not go through the session's gate.

use std::sync::Arc;

use achaja_core::claude::account::{self, Account, UsageWindow};
use achaja_core::claude::account_dir;
use achaja_core::claude::cleanup;
use achaja_core::claude::sessions::{self, Project, Session};
use achaja_core::error::{AppError, Result};
use achaja_core::paths::Paths;
use serde::Serialize;
use tauri::State;

use crate::host::AppState;

type StateRef<'a> = State<'a, Arc<AppState>>;

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| AppError::msg(e.to_string()))
}

#[tauri::command]
pub async fn claude_account(app_state: StateRef<'_>) -> Result<Account> {
    let own = account_dir::in_use(&app_state.paths);
    let mut found = blocking(account::account).await?;
    found.own = own;
    Ok(found)
}

/// A terminal with claude on Achaja's own account, to sign in or switch the account.
#[tauri::command]
pub fn claude_login(app_state: StateRef) -> Result<()> {
    account_dir::open_login(&app_state.paths)
}

/// The usage windows; with `cached` the last reading on disk (instant).
#[tauri::command]
pub async fn claude_usage(app_state: StateRef<'_>, cached: bool) -> Result<Vec<UsageWindow>> {
    if cached {
        return Ok(account::cached_usage(&app_state.paths));
    }
    account::usage(&app_state.paths, false).await
}

/// Token use and the estimated cost from state/tokens.jsonl (the statistics section).
#[tauri::command]
pub async fn claude_stats(app_state: StateRef<'_>) -> Result<achaja_core::tokens::stats::Stats> {
    let paths: Paths = app_state.paths.clone();
    blocking(move || achaja_core::tokens::stats::load(&paths)).await
}

#[derive(Serialize)]
pub struct Projects {
    projects: Vec<Project>,
    total: u64,
}

#[tauri::command]
pub async fn claude_projects() -> Result<Projects> {
    blocking(|| Projects {
        projects: sessions::projects(),
        total: sessions::size_of(&achaja_core::claude::trust::claude_home()),
    })
    .await
}

#[tauri::command]
pub async fn claude_sessions(app_state: StateRef<'_>, project: String) -> Result<Vec<Session>> {
    let paths: Paths = app_state.paths.clone();
    blocking(move || sessions::sessions(&paths, &project)).await
}

#[derive(Serialize)]
pub struct Deleted {
    freed: u64,
    errors: Vec<String>,
    /// sessions of the chosen projects left alone because they are in use
    kept: usize,
}

/// projects: whole projects; sessions: [project, session] pairs.
#[tauri::command]
pub async fn claude_delete(
    app_state: StateRef<'_>,
    projects: Vec<String>,
    sessions: Vec<(String, String)>,
) -> Result<Deleted> {
    let paths = app_state.paths.clone();
    blocking(move || {
        let mut out = Deleted {
            freed: 0,
            errors: Vec::new(),
            kept: 0,
        };
        for project in &projects {
            let deleted = cleanup::delete_project(&paths, project);
            out.freed += deleted.freed;
            out.kept += deleted.kept;
        }
        for (project, session) in sessions.iter().filter(|(project, _)| !projects.contains(project)) {
            match cleanup::delete_session(&paths, project, session) {
                Ok(freed) => out.freed += freed,
                Err(e) => out.errors.push(e.to_string()),
            }
        }
        out
    })
    .await
}

#[tauri::command]
pub async fn claude_clean_preview(app_state: StateRef<'_>, days: u64) -> Result<(usize, usize, u64)> {
    let paths = app_state.paths.clone();
    blocking(move || cleanup::clean(&paths, days, false)).await
}

#[tauri::command]
pub async fn claude_clean(app_state: StateRef<'_>, days: u64) -> Result<u64> {
    let paths = app_state.paths.clone();
    blocking(move || cleanup::clean(&paths, days, true).2).await
}

#[tauri::command]
pub fn claude_open_dir(project: Option<String>) -> Result<()> {
    let base = achaja_core::claude::trust::claude_home();
    let dir = match project {
        Some(project) if !project.contains(['/', '\\']) => sessions::projects_dir().join(project),
        _ => base,
    };
    achaja_core::process::show_folder(&dir)?;
    Ok(())
}
