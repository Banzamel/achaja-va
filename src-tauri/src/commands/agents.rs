//! The Agents tab: working and finished agents, the log of one, stop and remove, their
//! conversations, a message straight to one and its conversation in a terminal.

use std::sync::Arc;

use achaja_core::agents;
use achaja_core::error::{AppError, Result};
use achaja_core::json::{mtime, now, read_text, write_text};
use achaja_core::process::spawn_self;
use serde::Serialize;
use tauri::State;

use crate::host::AppState;

#[derive(Serialize)]
pub struct AgentRow {
    name: String,
    working: bool,
    minutes: u64,
    finished_at: f64,
}

#[tauri::command]
pub fn agents_list(app_state: State<'_, Arc<AppState>>) -> Vec<AgentRow> {
    let dir = app_state.paths.agents();
    let running = agents::running(&app_state.paths);
    let mut rows: Vec<AgentRow> = running
        .iter()
        .map(|(name, agent)| AgentRow {
            name: name.clone(),
            working: true,
            minutes: ((now() - agent["started"].as_f64().unwrap_or(now())) / 60.0).round() as u64,
            finished_at: 0.0,
        })
        .collect();
    let mut logs: Vec<_> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "log"))
        .collect();
    logs.sort_by(|a, b| mtime(b).total_cmp(&mtime(a)));
    for log in logs {
        let name = log
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !running.contains_key(&name) {
            rows.push(AgentRow {
                finished_at: mtime(&log),
                name,
                working: false,
                minutes: 0,
            });
        }
    }
    rows
}

/// (log text, its modification time) of one agent.
#[tauri::command]
pub fn agent_log(app_state: State<'_, Arc<AppState>>, name: String) -> (String, f64) {
    let file = app_state
        .paths
        .agents()
        .join(format!("{}.log", name.replace(['/', '\\'], "")));
    (read_text(&file).unwrap_or_default(), mtime(&file))
}

#[tauri::command]
pub async fn agent_stop(app_state: State<'_, Arc<AppState>>, name: String) -> Result<bool> {
    let paths = app_state.paths.clone();
    Ok(
        tauri::async_runtime::spawn_blocking(move || agents::stop(&paths, &name))
            .await
            .unwrap_or(false),
    )
}

/// A finished agent leaves the list; its log goes to state\agents\archive.
#[tauri::command]
pub fn agent_remove(app_state: State<'_, Arc<AppState>>, name: String) -> Result<()> {
    let dir = app_state.paths.agents();
    let name = name.replace(['/', '\\'], "");
    std::fs::create_dir_all(dir.join("archive"))?;
    std::fs::rename(
        dir.join(format!("{name}.log")),
        dir.join("archive").join(format!("{name}.log")),
    )?;
    Ok(())
}

/// The conversations of one agent, newest first (to go back to one of them).
#[tauri::command]
pub fn agent_conversations(app_state: State<'_, Arc<AppState>>, name: String) -> Vec<agents::history::Conversation> {
    agents::history::load(&app_state.paths, &name)
}

/// A message from the user straight to an agent: it continues `session` (or its last
/// conversation) in the background, its progress shows in the tab like any order.
#[tauri::command]
pub fn agent_send(
    app_state: State<'_, Arc<AppState>>,
    name: String,
    text: String,
    session: Option<String>,
) -> Result<()> {
    let paths = &app_state.paths;
    let config = achaja_core::config::load(paths)?;
    let (name, _) = agents::resolve::resolve(&name, &config)?;
    if agents::running(paths).contains_key(&name) {
        return Err(AppError::msg(format!("Agent {name} jeszcze pracuje.")));
    }
    let file = paths.agents().join(format!("{name}-message.txt"));
    write_text(&file, text.trim())?;
    let file = file.to_string_lossy().into_owned();
    let mut args = vec!["agent", "run", name.as_str(), "--prompt-file", file.as_str()];
    match session.as_deref().filter(|id| !id.is_empty()) {
        // the window's "new conversation" choice
        Some("new") => args.push("--new"),
        Some(id) => args.extend(["--session", id]),
        None => {}
    }
    spawn_self(&args, &paths.data)?;
    app_state.log(&format!("Wiadomosc do agenta {name}."));
    Ok(())
}

/// The agent's conversation in a terminal of its own, to talk to it directly.
#[tauri::command]
pub fn agent_console(app_state: State<'_, Arc<AppState>>, name: String, session: Option<String>) -> Result<()> {
    let config = achaja_core::config::load(&app_state.paths)?;
    let (name, folder) = agents::resolve::resolve(&name, &config)?;
    agents::console::open(&name, &folder, session.as_deref().filter(|id| !id.is_empty()))
}
