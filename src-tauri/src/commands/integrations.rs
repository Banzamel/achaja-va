//! The Integrations page: the account's MCP servers and their status, the user's own servers in
//! .mcp.json (add, change, switch, remove), and a new session so changes take effect.

use std::sync::Arc;

use achaja_core::connectors::inventory::Inventory;
use achaja_core::connectors::local::{self, LocalServer};
use achaja_core::connectors::{known, probe};
use achaja_core::error::{AppError, Result};
use serde::Serialize;
use tauri::State;

use crate::host::AppState;

type StateRef<'a> = State<'a, Arc<AppState>>;

#[derive(Serialize)]
pub struct Integrations {
    pub inventory: Inventory,
    pub local: Vec<LocalServer>,
    /// claude.ai connectors switched off for Achaja's session.
    pub disabled: Vec<String>,
    pub connect_url: &'static str,
}

/// Everything at once; `refresh` asks Claude Code again instead of the ten-minute cache.
#[tauri::command]
pub async fn integrations(app_state: StateRef<'_>, refresh: bool) -> Result<Integrations> {
    let paths = app_state.paths.clone();
    let inventory = tauri::async_runtime::spawn_blocking(move || probe(&paths, refresh))
        .await
        .map_err(|e| AppError::msg(e.to_string()))?;
    Ok(Integrations {
        inventory,
        local: local::list(&app_state.paths),
        disabled: achaja_core::connectors::switch::disabled(&app_state.paths.data),
        connect_url: known::CONNECT_URL,
    })
}

#[tauri::command]
pub fn mcp_save(app_state: StateRef, server: LocalServer, old: Option<String>) -> Result<()> {
    local::save(&app_state.paths, &server, old.as_deref())
}

#[tauri::command]
pub fn mcp_remove(app_state: StateRef, name: String) -> Result<()> {
    local::remove(&app_state.paths, &name)
}

#[tauri::command]
pub fn mcp_enable(app_state: StateRef, name: String, enabled: bool) -> Result<()> {
    local::set_enabled(&app_state.paths, &name, enabled)
}

/// A claude.ai connector on or off in Achaja's session (the account keeps it).
#[tauri::command]
pub fn connector_switch(app_state: StateRef, server: String, off: bool) -> Result<()> {
    achaja_core::connectors::switch::set(&app_state.paths.data, &server, off)
}

#[tauri::command]
pub fn session_restart(app_state: StateRef) {
    crate::host::listener::restart_session(&app_state);
}

/// "Check now" on the Today column: the calendar and the work news at the next tick of their loops.
#[tauri::command]
pub fn today_refresh(app_state: StateRef) {
    achaja_core::state::stamp(&app_state.paths, achaja_core::state::CALENDAR_REFRESH);
    achaja_core::state::stamp(&app_state.paths, achaja_core::state::NEWS_REFRESH);
}

/// Work news at a glance (the window's Today panel).
#[tauri::command]
pub fn news_overview(app_state: StateRef) -> achaja_core::news::overview::Overview {
    achaja_core::news::overview::overview(&app_state.paths)
}
