//! Start-up: the data folder in the install folder (written there or nowhere), one running
//! Achaja (a second start shows the first one's window or settings), the data a Python version
//! left in the install folder, then the window, the tray and the assistant's threads.
//!   Achaja.exe              the window (--minimized: in the tray; --continue: resume the conversation)
//!   Achaja.exe --settings   the window on its Settings view (of the running Achaja, or a new start)

use std::sync::Arc;
use std::time::{Duration, Instant};

use achaja_core::json::now;
use achaja_core::paths::{ensure_dirs, paths, Paths};
use achaja_core::process::single_instance;
use achaja_core::state::{self, APP, SETTINGS_FLAG, SHOW_FLAG};
use serde_json::json;
use tauri::App;

use crate::host::{self, AppState};
use crate::window::{fatal, main_window};

/// Chat lines kept in chat.jsonl across starts.
const CHAT_KEEP: usize = 400;
/// The name the running Achaja window holds (a mutex on Windows, state/<name>.lock elsewhere).
const INSTANCE: &str = "AchajaListener";
/// How long a second start waits for the running Achaja to answer or to finish quitting.
const TAKE_OVER_WAIT: Duration = Duration::from_secs(8);
const TAKE_OVER_STEP: Duration = Duration::from_millis(200);

pub struct Start {
    pub state: Arc<AppState>,
    minimized: bool,
    resume: bool,
}

/// One Achaja at a time, however many times it is clicked. A later start asks the running one to
/// show its window (or Settings) and leaves quietly; when that one is just quitting (its request
/// is not taken), the later start waits for it and takes over.
fn become_the_one(paths: &Paths, settings: bool) -> bool {
    // requests left by starts from before this one are void
    state::clear(paths, SHOW_FLAG);
    state::clear(paths, SETTINGS_FLAG);
    if single_instance(INSTANCE) {
        return true;
    }
    let flag = if settings { SETTINGS_FLAG } else { SHOW_FLAG };
    state::write(paths, flag, &json!({ "at": now() }));
    let deadline = Instant::now() + TAKE_OVER_WAIT;
    while Instant::now() < deadline {
        std::thread::sleep(TAKE_OVER_STEP);
        if !paths.state_file(flag).exists() {
            return false; // the running Achaja has shown itself
        }
        if single_instance(INSTANCE) {
            state::clear(paths, flag);
            return true;
        }
    }
    false
}

pub fn prepare(args: &[String]) -> Option<Start> {
    let has = |flag: &str| args.iter().any(|arg| arg == flag);
    // macOS: before any thread starts, as changing the environment is not thread-safe
    achaja_core::process::adopt_login_path();
    let paths = paths().clone();
    if let Err(error) = ensure_dirs(&paths) {
        fatal::show(&format!(
            "Achaja keeps its data next to the program, but cannot write there:\n{error}\n\nReinstall it into a folder you can write to, e.g. C:\\Banzamel\\Achaja."
        ));
        return None;
    }
    // Achaja's own Claude account: claude, hooks and helpers started from here inherit it
    achaja_core::claude::account_dir::adopt(&paths, &achaja_core::config::peek(&paths));
    achaja_core::runtime::install_tls();
    crate::window::migrate::from_python(&paths);
    let settings = has("--settings");
    if !become_the_one(&paths, settings) {
        return None;
    }
    state::write(&paths, APP, &json!({ "pid": std::process::id() }));
    // a settings window of an earlier test build had its own WebView2 profile
    let _ = std::fs::remove_dir_all(paths.data.join("webview-settings"));
    let config = achaja_core::config::peek(&paths);
    Some(Start {
        state: Arc::new(AppState::new(paths, config, settings)),
        minimized: has("--minimized") && !settings,
        resume: has("--continue"),
    })
}

pub fn setup(app: &mut App, start: &Start) -> tauri::Result<()> {
    let handle = app.handle().clone();
    let app_state = start.state.clone();
    if app_state.config().bool_or("app.tray", true) {
        crate::tray::create(&handle)?;
    }
    // the first start (no config.json yet) shows the wizard even when started --minimized
    main_window::create(
        &handle,
        &app_state,
        !start.minimized || !app_state.paths.config().exists(),
    )?;
    achaja_core::chat::trim(&app_state.paths, CHAT_KEEP);
    if app_state.paths.config().exists() {
        // Claude's workspace in data\.claude is complete even before the session starts
        if let Err(error) = achaja_core::claude::workspace::write_files(&app_state.paths, &app_state.config()) {
            app_state.log(&format!("BLAD przygotowania .claude: {error}"));
        }
        host::listener::start(&app_state, start.resume);
        host::model::ensure(&app_state);
        if achaja_core::claude::account_dir::in_use(&app_state.paths)
            && !achaja_core::claude::account::account().logged_in
        {
            app_state.note("@claude_login");
        }
    } else {
        // the first start after installing: the window opens on the settings wizard (the page
        // asks app_info); saving it writes config.json and the supervisor starts the listener
        app_state.first_run.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    host::screen::spawn(app_state.clone());
    host::supervisor::spawn(handle, app_state);
    Ok(())
}
