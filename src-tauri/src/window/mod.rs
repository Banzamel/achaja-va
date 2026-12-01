//! Achaja's one window (settings are a view inside it), a start-up error box, the move of the
//! Python version's data, and what the X button does.

pub mod fatal;
pub mod main_window;
pub mod migrate;

use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager, RunEvent, Window, WindowEvent};

use crate::host::AppState;

/// Windows 11 gives the frameless window its border, shadow and rounded corners through Tauri's
/// window shadow. On Windows 10 that frame has no top edge, so it stays off and the page draws a
/// 1px border on all four sides instead (src/shared/ui/titlebar).
#[cfg(windows)]
pub fn native_frame() -> bool {
    windows_version::OsVersion::current().build >= 22000
}

#[cfg(not(windows))]
pub fn native_frame() -> bool {
    false
}

/// Closing the main window quits Achaja completely (the listener, the Claude session and all
/// in the background); minimizing it puts it away in the tray (the menu bar on macOS), or the
/// taskbar when the tray icon is off.
pub fn on_event(window: &Window, event: &WindowEvent) {
    if window.label() != main_window::LABEL {
        return;
    }
    let app = window.app_handle();
    let app_state = app.state::<Arc<AppState>>();
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            if app_state.quitting() {
                return;
            }
            api.prevent_close();
            quit(app, &app_state);
        }
        #[cfg(target_os = "macos")]
        WindowEvent::Focused(true) => main_window::on_focus(app),
        // macOS minimizes to the Dock (main_window::minimize); only Windows moves it to the tray
        #[cfg(not(target_os = "macos"))]
        WindowEvent::Resized(_) => {
            let minimized = window.is_minimized().unwrap_or(false);
            if minimized && app.tray_by_id(crate::tray::ID).is_some() {
                main_window::hide(app);
            }
        }
        _ => {}
    }
}

/// Events of the whole app. macOS: a click on the Dock icon of the running Achaja brings its
/// window back, and Cmd+Q (or quitting from the Dock) closes everything as the X does.
pub fn on_run_event(app: &AppHandle, event: RunEvent) {
    match event {
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => main_window::show(app),
        RunEvent::ExitRequested { api, .. } => {
            let app_state = app.state::<Arc<AppState>>();
            if !app_state.quitting() {
                api.prevent_exit();
                quit(app, &app_state);
            }
        }
        _ => {}
    }
}

/// The window goes at once; stopping the session and the background takes a moment after it.
fn quit(app: &AppHandle, app_state: &AppState) {
    main_window::hide(app);
    crate::commands::assistant::quit_app(app, app_state, false);
}

/// Shows the window on its Settings view (the menu, the tray, `Achaja.exe --settings`).
pub fn open_settings(app: &AppHandle) {
    main_window::show(app);
    let _ = app.emit_to(main_window::LABEL, "achaja://open-settings", ());
}
