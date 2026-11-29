//! The menu's system actions: editing config.json, backups, links, updates, and starting with
//! the system (Windows: the HKCU Run entry, nothing is written into the user profile; macOS: a
//! LaunchAgent).

use std::sync::Arc;

use achaja_core::error::{AppError, Result};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::host::AppState;

type StateRef<'a> = State<'a, Arc<AppState>>;

#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[tauri::command]
pub fn edit_config(app_state: StateRef) -> Result<()> {
    achaja_core::config::load_raw(&app_state.paths)?; // creates it from the template when missing
    achaja_core::process::edit_text(&app_state.paths.config())?;
    Ok(())
}

/// (file name, file count) of a new backup.
#[tauri::command]
pub async fn backup_now(app_state: StateRef<'_>) -> Result<(String, usize)> {
    let paths = app_state.paths.clone();
    let (file, count) = tauri::async_runtime::spawn_blocking(move || achaja_core::backup::create(&paths, ""))
        .await
        .map_err(|e| AppError::msg(e.to_string()))??;
    Ok((
        file.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        count,
    ))
}

#[tauri::command]
pub fn open_backups(app_state: StateRef) -> Result<()> {
    let folder = achaja_core::backup::settings(&app_state.paths).folder;
    std::fs::create_dir_all(&folder)?;
    achaja_core::process::show_folder(&folder)?;
    Ok(())
}

#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<()> {
    if !url.starts_with("https://") {
        return Err(AppError::msg("only https links"));
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| AppError::msg(e.to_string()))
}

#[tauri::command]
pub fn update_check(app: AppHandle, app_state: StateRef) {
    crate::updater::check(app, app_state.inner().clone(), true, false);
}

#[tauri::command]
pub fn update_install(app: AppHandle, app_state: StateRef) {
    crate::commands::assistant::quit_app(&app, &app_state, true);
}

#[cfg(windows)]
pub fn autostart_get() -> bool {
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    key.open_subkey(RUN_KEY)
        .and_then(|run| run.get_value::<String, _>("Achaja"))
        .is_ok()
}

#[cfg(windows)]
pub fn autostart_set(on: bool) -> Result<()> {
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let (run, _) = key.create_subkey(RUN_KEY)?;
    if on {
        let exe = achaja_core::paths::paths().exe.clone();
        run.set_value("Achaja", &format!("\"{}\" --minimized", exe.display()))?;
    } else {
        let _ = run.delete_value("Achaja");
    }
    Ok(())
}

/// macOS: a login item as a LaunchAgent in ~/Library/LaunchAgents (what "Open at Login" of
/// apps without a helper does).
#[cfg(target_os = "macos")]
fn launch_agent() -> std::path::PathBuf {
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    home.join("Library")
        .join("LaunchAgents")
        .join("pl.banzamel.achaja.plist")
}

#[cfg(target_os = "macos")]
pub fn autostart_get() -> bool {
    launch_agent().is_file()
}

#[cfg(target_os = "macos")]
pub fn autostart_set(on: bool) -> Result<()> {
    let file = launch_agent();
    if !on {
        let _ = std::fs::remove_file(&file);
        return Ok(());
    }
    let exe = achaja_core::paths::paths().exe.display().to_string();
    let exe = exe.replace('&', "&amp;").replace('<', "&lt;");
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>pl.banzamel.achaja</string>
  <key>ProgramArguments</key><array><string>{exe}</string><string>--minimized</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#
    );
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&file, plist)?;
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn autostart_get() -> bool {
    false
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn autostart_set(_on: bool) -> Result<()> {
    Ok(())
}
