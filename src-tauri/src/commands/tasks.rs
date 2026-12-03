//! The Tasks view: the board, a new task, an edited task (title, note, column, progress), delete.

use std::sync::Arc;

use achaja_core::error::Result;
use achaja_core::tasks::store::{self, Task};
use tauri::State;

use crate::host::AppState;

#[tauri::command]
pub fn tasks_list(app_state: State<'_, Arc<AppState>>) -> Vec<Task> {
    store::load(&app_state.paths).tasks
}

#[tauri::command]
pub fn tasks_add(app_state: State<'_, Arc<AppState>>, title: String) -> Result<Task> {
    store::add(&app_state.paths, &title, "")
}

#[tauri::command]
pub fn tasks_update(app_state: State<'_, Arc<AppState>>, task: Task) -> Result<Task> {
    store::update(&app_state.paths, task)
}

#[tauri::command]
pub fn tasks_remove(app_state: State<'_, Arc<AppState>>, id: u64) -> Result<bool> {
    store::remove(&app_state.paths, id)
}
