//! A desktop notification (Windows toast) for a piece of news. Shown under Achaja's own app id
//! when the installer's Start menu shortcut carries it; in development (no shortcut, ACHAJA_RESOURCES set) Windows
//! would drop such a toast, so it goes out under PowerShell's id instead.

use serde_json::Value;

#[cfg(windows)]
pub fn show(alert: &Value) {
    use tauri_winrt_notification::{Duration, Toast};
    let title = alert["title"].as_str().unwrap_or("Achaja");
    let text = alert["text"].as_str().unwrap_or("");
    let app_id = if cfg!(debug_assertions) || std::env::var_os("ACHAJA_RESOURCES").is_some() {
        Toast::POWERSHELL_APP_ID
    } else {
        "pl.banzamel.achaja"
    };
    let _ = Toast::new(app_id)
        .title(title)
        .text1(text)
        .duration(Duration::Short)
        .show();
}

#[cfg(not(windows))]
pub fn show(_alert: &Value) {}
