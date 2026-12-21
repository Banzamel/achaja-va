//! The window's look: the background mode and a stamp of the picture (the window reloads it only
//! when the stamp changes), the bytes of that picture, the size setting and the quick commands.

use std::sync::Arc;

use achaja_core::error::AppError;
use achaja_core::settings::look_form::{self, QuickAction};
use serde::Serialize;
use tauri::ipc::Response;
use tauri::State;

use crate::host::AppState;

type StateRef<'a> = State<'a, Arc<AppState>>;

#[derive(Serialize)]
pub struct Look {
    /// "classic" or "orzel".
    pub style: String,
    /// "it" or "business": which sections the menu shows.
    pub profile: String,
    pub background: String,
    /// Empty when there is no picture to show.
    pub stamp: String,
    pub background_dim: u32,
    pub ui_scale: String,
    pub fullscreen: bool,
    pub quick_actions: Vec<QuickAction>,
}

/// Off the main thread: on macOS finding the picture may run osascript, sips or Quick Look.
#[tauri::command(async)]
pub fn look_info(app_state: StateRef) -> Look {
    let config = achaja_core::config::load_or_default(&app_state.paths);
    let form = look_form::load(&config);
    let stamp = achaja_core::wallpaper::current(&config)
        .map(|path| achaja_core::wallpaper::stamp(&path))
        .unwrap_or_default();
    // where the desktop picture was looked for (macOS): a line only when the outcome changes
    if let Some(note) = achaja_core::wallpaper::take_note() {
        app_state.log(&note);
    }
    Look {
        style: form.style,
        profile: form.profile,
        background: form.background,
        stamp,
        background_dim: form.background_dim,
        ui_scale: form.ui_scale,
        fullscreen: form.fullscreen,
        quick_actions: form.quick_actions,
    }
}

/// The current picture as raw bytes (an ArrayBuffer in the window), empty when there is none.
#[tauri::command(async)]
pub fn wallpaper_bytes(app_state: StateRef) -> Response {
    let config = achaja_core::config::load_or_default(&app_state.paths);
    Response::new(achaja_core::wallpaper::bytes(&config).unwrap_or_default())
}

/// The light/dark switch of the top bar: app.theme only ("auto", "light" or "dark").
#[tauri::command]
pub fn set_theme(app_state: StateRef, theme: String) -> Result<(), AppError> {
    achaja_core::settings::theme::save(&app_state.paths, &theme)
}
