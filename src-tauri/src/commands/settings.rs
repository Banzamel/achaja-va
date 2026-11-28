//! The Settings view: the form, saving it, and its helpers — audio devices, Cast speakers,
//! testing a mail account or Home Assistant, phones with the HA app, the speech model.

use std::sync::Arc;

use achaja_core::error::{AppError, Result};
use achaja_core::settings::form::AccountForm;
use achaja_core::settings::{self, SettingsForm};
use achaja_core::voice::devices::DeviceNames;
use serde_json::json;
use tauri::{AppHandle, Emitter, State};

use crate::host::AppState;

type StateRef<'a> = State<'a, Arc<AppState>>;

#[tauri::command]
pub fn settings_load(app_state: StateRef) -> Result<SettingsForm> {
    let editing = app_state.paths.config().exists() && !app_state.first_run.load(std::sync::atomic::Ordering::Relaxed);
    let raw = achaja_core::config::peek_raw(&app_state.paths);
    let mut form = settings::load(&app_state.paths, &raw, editing);
    form.autostart = crate::commands::system::autostart_get();
    Ok(form)
}

#[tauri::command]
pub fn settings_save(app_state: StateRef, form: SettingsForm) -> Result<()> {
    // the listener cannot start without the speech model of the language: the window offers it
    let raw = achaja_core::config::peek_raw(&app_state.paths);
    if let Some(model) = settings::model_missing(&app_state.paths, &raw, &form.language) {
        return Err(AppError::msg(format!("model:{model}")));
    }
    settings::apply(&app_state.paths, &form)?;
    app_state.first_run.store(false, std::sync::atomic::Ordering::Relaxed);
    crate::commands::system::autostart_set(form.autostart)?;
    Ok(())
}

#[tauri::command]
pub async fn audio_devices() -> DeviceNames {
    tauri::async_runtime::spawn_blocking(achaja_core::voice::devices::list)
        .await
        .unwrap_or_default()
}

#[tauri::command]
pub async fn cast_discover() -> Vec<achaja_core::cast::Speaker> {
    tauri::async_runtime::spawn_blocking(|| achaja_core::cast::discover(6))
        .await
        .unwrap_or_default()
}

/// Tests one account of the form (an empty password = the saved one).
#[tauri::command]
pub async fn mail_test(app_state: StateRef<'_>, row: AccountForm) -> Result<Vec<(bool, String)>> {
    if row.host.trim().is_empty() || row.user.trim().is_empty() {
        return Ok(vec![(false, "Podaj serwer i login.".into())]);
    }
    let raw = achaja_core::config::peek_raw(&app_state.paths);
    let saved = raw["mail"]["accounts"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .find(|account| {
            format!(
                "{}@{}",
                account["user"].as_str().unwrap_or(""),
                account["host"].as_str().unwrap_or("")
            ) == row.key
        })
        .unwrap_or(json!({}));
    // the form's fields over the saved account (the password stays when the form leaves it empty)
    let mut account = saved.clone();
    for (key, value) in [
        ("name", json!(row.name)),
        ("host", json!(row.host)),
        ("user", json!(row.user)),
        ("security", json!(row.security)),
        ("port", json!(row.port)),
    ] {
        account[key] = value;
    }
    if !row.password.is_empty() {
        account["password"] = json!(row.password);
    }
    let config =
        achaja_core::config::Config::new(json!({"language": raw["language"], "mail": {"accounts": [account]}}));
    let Some(account) = achaja_core::mail::accounts::accounts(&config, true).into_iter().next() else {
        return Ok(vec![(false, "Podaj serwer i login.".into())]);
    };
    Ok(achaja_core::mail::test_account(&account).await)
}

#[tauri::command]
pub async fn ha_test(app_state: StateRef<'_>, url: String, token: String) -> Result<(bool, String)> {
    Ok(achaja_core::homeassistant::test(&app_state.paths, &url, &token).await)
}

/// The claude.ai connectors (gmail, calendar) and their status, for the phone alerts settings.
#[tauri::command]
pub async fn phone_connectors(
    app_state: StateRef<'_>,
    refresh: bool,
) -> Result<std::collections::BTreeMap<String, String>> {
    let paths = app_state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || achaja_core::connectors::probe(&paths, refresh).statuses())
        .await
        .map_err(|e| AppError::msg(e.to_string()))
}

/// The phone alerts at a glance (the window's Today panel).
#[tauri::command]
pub fn phone_overview(app_state: StateRef<'_>) -> achaja_core::phone::overview::Overview {
    achaja_core::phone::overview::overview(&app_state.paths)
}

#[tauri::command]
pub async fn ha_phones(app_state: StateRef<'_>, url: String, token: String) -> Result<Vec<String>> {
    Ok(achaja_core::homeassistant::find_phones(&app_state.paths, &url, &token).await)
}

/// The model a language needs when it is not downloaded yet.
#[tauri::command]
pub fn model_status(app_state: StateRef, language: String) -> Result<Option<String>> {
    let raw = achaja_core::config::peek_raw(&app_state.paths);
    Ok(settings::model_missing(&app_state.paths, &raw, &language))
}

/// Downloads a speech model; progress as "achaja://model-progress" events (0..1).
#[tauri::command]
pub async fn model_download(app: AppHandle, app_state: StateRef<'_>, name: String) -> Result<()> {
    let progress = move |f: f64| {
        let _ = app.emit("achaja://model-progress", f);
    };
    achaja_core::stt::download_model(&app_state.paths, &name, &progress).await?;
    Ok(())
}
