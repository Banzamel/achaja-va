//! The bridge's status line for the window (never the posts): read from state\bridge.json.

use std::sync::Arc;

use achaja_core::bridge::{status, Status};
use tauri::State;

use crate::host::AppState;

#[tauri::command]
pub fn bridge_status(app_state: State<'_, Arc<AppState>>) -> Status {
    status::current(&app_state.paths)
}
