//! The window's look: the background mode and a stamp of the picture (the window reloads it only
//! when the stamp changes), the bytes of that picture, the size setting and the quick commands.

use std::sync::Arc;

use achaja_core::settings::look_form::{self, QuickAction};
use serde::Serialize;
use tauri::ipc::Response;
use tauri::State;

use crate::host::AppState;

type St<'a> = State<'a, Arc<AppState>>;

#[derive(Serialize)]
pub struct Look {
    pub background: String,
    /// Empty when there is no picture to show.
    pub stamp: String,
    pub ui_scale: String,
    pub fullscreen: bool,
    pub quick_actions: Vec<QuickAction>,
}

#[tauri::command]
pub fn look_info(st: St) -> Look {
    let cfg = achaja_core::config::load_or_default(&st.paths);
    let form = look_form::load(&cfg);
    let stamp = achaja_core::wallpaper::current(&cfg)
        .map(|p| achaja_core::wallpaper::stamp(&p))
        .unwrap_or_default();
    Look {
        background: form.background,
        stamp,
        ui_scale: form.ui_scale,
        fullscreen: form.fullscreen,
        quick_actions: form.quick_actions,
    }
}

/// The current picture as raw bytes (an ArrayBuffer in the window), empty when there is none.
#[tauri::command]
pub fn wallpaper_bytes(st: St) -> Response {
    let cfg = achaja_core::config::load_or_default(&st.paths);
    Response::new(achaja_core::wallpaper::bytes(&cfg).unwrap_or_default())
}
