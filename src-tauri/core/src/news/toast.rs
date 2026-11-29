//! A desktop notification (a Windows toast, a macOS notification) for a piece of news. Shown under Achaja's own app id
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

/// macOS: a notification through AppleScript.
#[cfg(target_os = "macos")]
pub fn show(alert: &Value) {
    use crate::process::{apple_quote, apple_script};
    let title = alert["title"].as_str().unwrap_or("Achaja");
    let text = alert["text"].as_str().unwrap_or("");
    let script = format!(
        "display notification {} with title {}",
        apple_quote(text),
        apple_quote(title)
    );
    apple_script(&script, false);
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn show(_alert: &Value) {}
