//! The speech model of the chosen language, fetched at start when it is missing (a new install,
//! or a model deleted by hand): a note says so in the conversation, and the listener starts
//! again once it is there, instead of an error only the log shows.

use std::sync::Arc;

use super::AppState;

pub fn ensure(app_state: &Arc<AppState>) {
    let raw = achaja_core::config::peek_raw(&app_state.paths);
    let language = app_state.config().language();
    let Some(name) = achaja_core::settings::model_missing(&app_state.paths, &raw, &language) else {
        return;
    };
    app_state.note("@model_download");
    app_state.log(&format!("Brak modelu mowy {name} - pobieram."));
    let app_state = app_state.clone();
    tauri::async_runtime::spawn(async move {
        let quiet = |_: f64| {};
        match achaja_core::stt::download_model(&app_state.paths, &name, &quiet).await {
            Ok(_) => {
                app_state.log(&format!("Pobrano model mowy {name}."));
                app_state.note("@model_ready");
                super::listener::restart(&app_state);
            }
            Err(error) => {
                app_state.log(&format!("BLAD pobierania modelu mowy {name}: {error}"));
                app_state.note("@model_failed");
            }
        }
    });
}
