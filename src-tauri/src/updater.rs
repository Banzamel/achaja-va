//! Self-update from GitHub Releases (signed latest.json): checked 20 s after the start and every
//! 15 minutes, downloaded in the background (app.update_auto_download), installed when Achaja
//! quits (app.update_install_on_quit) or at once with "Install now" — then it starts again.
//! The installer keeps settings and data.

use std::sync::{Arc, Mutex};

use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::host::AppState;

static READY: Mutex<Option<(Update, Vec<u8>)>> = Mutex::new(None);
static BUSY: Mutex<bool> = Mutex::new(false);

fn set(app_state: &AppState, change: impl FnOnce(&mut crate::host::state::UpdateView)) {
    if let Ok(mut view) = app_state.update.lock() {
        change(&mut view);
    }
}

pub fn ready() -> bool {
    READY.lock().map(|ready| ready.is_some()).unwrap_or(false)
}

/// Checks (and downloads when allowed); with `install` installs right after, restarting Achaja.
pub fn check(app: AppHandle, app_state: Arc<AppState>, manual: bool, install: bool) {
    if install && ready() {
        return install_now(&app, &app_state, true);
    }
    {
        let Ok(mut busy) = BUSY.lock() else { return };
        if *busy {
            return;
        }
        *busy = true;
    }
    tauri::async_runtime::spawn(async move {
        set(&app_state, |view| {
            view.phase = "checking".into();
            view.manual = manual;
        });
        let result = run(&app, &app_state, manual || install).await;
        if let Err(error) = result {
            app_state.log(&format!("Aktualizacja: {error}"));
            set(&app_state, |view| {
                view.phase = if manual { "error".into() } else { String::new() };
                view.error = error;
            });
        }
        if let Ok(mut busy) = BUSY.lock() {
            *busy = false;
        }
        if install && ready() {
            install_now(&app, &app_state, true);
        }
    });
}

async fn run(app: &AppHandle, app_state: &AppState, download: bool) -> Result<(), String> {
    if cfg!(debug_assertions) {
        set(app_state, |view| {
            view.phase = if view.manual { "latest".into() } else { String::new() }
        });
        return Ok(()); // development builds do not update themselves
    }
    let updater = app.updater().map_err(|e| e.to_string())?;
    let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
        set(app_state, |view| {
            view.phase = if view.manual { "latest".into() } else { String::new() }
        });
        return Ok(());
    };
    let version = update.version.clone();
    // downloaded already, waiting for the quit: the check every 15 minutes must not fetch it again
    let waiting = READY
        .lock()
        .ok()
        .and_then(|ready| ready.as_ref().map(|(known, _)| known.version.clone()));
    if waiting.as_deref() == Some(version.as_str()) {
        set(app_state, |view| {
            view.phase = "ready".into();
            view.version = version;
        });
        return Ok(());
    }
    achaja_core::update::save_notes(&app_state.paths, &version, update.body.as_deref().unwrap_or(""));
    if !(download || app_state.config().bool_or("app.update_auto_download", true)) {
        set(app_state, |view| {
            view.phase = "available".into();
            view.version = version;
        });
        return Ok(());
    }
    let bytes = fetch_installer(app_state, &update, &version).await?;
    app_state.log(&format!("Pobrano nowa wersje {version}."));
    if let Ok(mut ready) = READY.lock() {
        *ready = Some((update, bytes));
    }
    set(app_state, |view| {
        view.phase = "ready".into();
        view.version = version;
    });
    Ok(())
}

/// Downloads the installer, showing the progress in the window.
async fn fetch_installer(app_state: &AppState, update: &Update, version: &str) -> Result<Vec<u8>, String> {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    let total = AtomicU64::new(0);
    let received = AtomicU64::new(0);
    update
        .download(
            |chunk, length| {
                if let Some(length) = length {
                    total.store(length, Relaxed);
                }
                let done = received.fetch_add(chunk as u64, Relaxed) + chunk as u64;
                let expected = total.load(Relaxed).max(1);
                set(app_state, |view| {
                    view.phase = "downloading".into();
                    view.version = version.to_string();
                    view.pct = (done * 100 / expected) as u32;
                });
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())
}

/// Closes everything and runs the installer (it starts Achaja again when `restart`).
pub fn install_now(app: &AppHandle, app_state: &AppState, restart: bool) {
    let Some((update, bytes)) = READY.lock().ok().and_then(|mut ready| ready.take()) else {
        return;
    };
    crate::window::main_window::save_geometry(app, app_state);
    crate::host::shutdown::stop_everything(app_state);
    let update = update.restart_after_install(restart);
    let installed = update.install(bytes);
    if let Err(error) = &installed {
        app_state.log(&format!("Instalacja aktualizacji: {error}"));
    }
    // macOS only swaps Achaja.app in place (the Windows installer starts Achaja itself): the new
    // bundle is started from the same path
    #[cfg(not(windows))]
    if restart && installed.is_ok() {
        app.restart();
    }
}
