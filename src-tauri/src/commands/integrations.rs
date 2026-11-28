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

type St<'a> = State<'a, Arc<AppState>>;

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
pub async fn integrations(st: St<'_>, refresh: bool) -> Result<Integrations> {
    let paths = st.paths.clone();
    let inventory = tauri::async_runtime::spawn_blocking(move || probe(&paths, refresh))
        .await
        .map_err(|e| AppError::msg(e.to_string()))?;
    Ok(Integrations {
        inventory,
        local: local::list(&st.paths),
        disabled: achaja_core::connectors::switch::disabled(&st.paths.data),
        connect_url: known::CONNECT_URL,
    })
}

#[tauri::command]
pub fn mcp_save(st: St, server: LocalServer, old: Option<String>) -> Result<()> {
    local::save(&st.paths, &server, old.as_deref())
}

#[tauri::command]
pub fn mcp_remove(st: St, name: String) -> Result<()> {
    local::remove(&st.paths, &name)
}

#[tauri::command]
pub fn mcp_enable(st: St, name: String, enabled: bool) -> Result<()> {
    local::set_enabled(&st.paths, &name, enabled)
}

/// A claude.ai connector on or off in Achaja's session (the account keeps it).
#[tauri::command]
pub fn connector_switch(st: St, server: String, off: bool) -> Result<()> {
    achaja_core::connectors::switch::set(&st.paths.data, &server, off)
}

#[tauri::command]
pub fn session_restart(st: St) {
    crate::host::listener::restart_session(&st);
}

/// Work news at a glance (the window's Today panel).
#[tauri::command]
pub fn news_overview(st: St) -> achaja_core::news::overview::Overview {
    achaja_core::news::overview::overview(&st.paths)
}
