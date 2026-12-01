//! The main window's assistant: one snapshot every few hundred milliseconds (the listener's
//! state, the Claude console, the session's work state, new log lines, notes and chat messages)
//! and the actions of its buttons, menu and tray.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use achaja_core::chat::{self, ChatLine};
use achaja_core::console::screen::Screen;
use achaja_core::error::Result;
use achaja_core::listener::Request;
use achaja_core::state;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::host::state::{FeedItem, UpdateView};
use crate::host::AppState;

type StateRef<'a> = State<'a, Arc<AppState>>;

/// Messages the window shows when it opens.
const HISTORY_LINES: usize = 60;

#[derive(Serialize)]
pub struct AppInfo {
    version: String,
    language: String,
    theme: String,
    hint_words: HintWords,
    data: String,
    /// No config.json yet: the page starts on the settings wizard.
    first_run: bool,
    /// Started with --settings: the page starts on Settings (once).
    open_settings: bool,
}

#[derive(Serialize)]
pub struct HintWords {
    end: String,
    cancel: String,
    clear: String,
}

#[derive(Serialize)]
pub struct Tick {
    state: String,
    paused: bool,
    heard: String,
    problem: Option<String>,
    screen: Option<Screen>,
    work: String,
    work_since: f64,
    work_kind: String,
    speaking: bool,
    feed: Vec<FeedItem>,
    chat: Vec<ChatLine>,
    chat_offset: u64,
    update: UpdateView,
    tray: bool,
    /// [busy, set by the call detector]
    busy: (bool, bool),
    /// The voice is off: nothing is said aloud.
    muted: bool,
}

#[tauri::command]
pub fn app_info(app_state: StateRef) -> AppInfo {
    let config = app_state.config();
    AppInfo {
        version: achaja_core::VERSION.into(),
        language: config.language(),
        theme: config.str_or("app.theme", "auto"),
        hint_words: HintWords {
            end: config.first("wake.end", "wykonaj"),
            cancel: config.first("wake.cancel", "anuluj"),
            clear: config.first("wake.clear", "nowa rozmowa"),
        },
        data: app_state.paths.data.to_string_lossy().into_owned(),
        first_run: app_state.first_run.load(Ordering::Relaxed),
        open_settings: app_state.open_settings.swap(false, Ordering::Relaxed),
    }
}

#[tauri::command]
pub fn tick(app: AppHandle, app_state: StateRef, feed_after: u64, chat_offset: u64) -> Tick {
    let bridge = app_state.bridge();
    let term_open = app_state.term_open.load(Ordering::Relaxed);
    let mut screen = app_state
        .claude_pid()
        .and_then(|_| app_state.screen.lock().ok().and_then(|screen| screen.clone()));
    if let (Some(screen), false) = (screen.as_mut(), term_open) {
        screen.lines.clear(); // the lines only for the Terminal tab
    }
    let (work, work_since, work_kind) = state::work(&app_state.paths);
    let (chat, chat_offset) = chat::read_since(&app_state.paths, chat_offset);
    Tick {
        state: bridge.as_ref().map(|bridge| bridge.state()).unwrap_or_else(|| {
            if app_state.no_listener {
                "off".into()
            } else {
                "start".into()
            }
        }),
        paused: bridge.as_ref().is_some_and(|bridge| bridge.paused()),
        heard: bridge.as_ref().map(|bridge| bridge.heard()).unwrap_or_default(),
        problem: bridge.as_ref().and_then(|bridge| bridge.take_problem()),
        screen,
        work,
        work_since,
        work_kind,
        speaking: state::speaking(&app_state.paths),
        busy: {
            let (on, auto, _) = achaja_core::voice::busy::status(&app_state.paths);
            (on, auto)
        },
        muted: achaja_core::voice::muted::is_muted(&app_state.paths),
        feed: app_state
            .feed
            .lock()
            .map(|feed| feed.since(feed_after))
            .unwrap_or_default(),
        chat,
        chat_offset,
        update: app_state.update.lock().map(|update| update.clone()).unwrap_or_default(),
        tray: app.tray_by_id(crate::tray::ID).is_some(),
    }
}

/// The conversation's last messages and the offset to read new ones from.
#[tauri::command]
pub fn chat_history(app_state: StateRef) -> (Vec<ChatLine>, u64) {
    chat::last(&app_state.paths, HISTORY_LINES)
}

/// record | send | cancel | clear | talk | type:<text> | keys:<k1,k2> | say:<text>
#[tauri::command]
pub fn request(app_state: StateRef, action: String) {
    let Some(bridge) = app_state.bridge() else { return };
    let request = match action.as_str() {
        "record" => Request::Record,
        "send" => Request::Send,
        "cancel" => Request::Cancel,
        "clear" => Request::Clear,
        "talk" => return crate::tray::talk(&app_state),
        other if other.starts_with("type:") => Request::Type(other[5..].to_string()),
        other if other.starts_with("keys:") => Request::Keys(other[5..].split(',').map(str::to_string).collect()),
        other if other.starts_with("say:") => return achaja_core::voice::speak::say(&app_state.paths, &other[4..]),
        _ => return,
    };
    bridge.request(request);
}

#[tauri::command]
pub fn set_paused(app_state: StateRef, paused: bool) {
    if let Some(bridge) = app_state.bridge() {
        bridge.paused.store(paused, Ordering::Relaxed);
    }
}

#[tauri::command]
pub fn set_terminal_open(app_state: StateRef, open: bool) {
    app_state.term_open.store(open, Ordering::Relaxed);
}

/// Shows or hides Claude's console window; where there is none (macOS, or a console Windows
/// would not show) the Terminal tab shows the session instead.
#[tauri::command]
pub fn toggle_console(app: AppHandle, app_state: StateRef) {
    let Some(pid) = app_state.claude_pid() else { return };
    let visible = achaja_core::console::is_visible(pid);
    if !achaja_core::console::set_visible(pid, !visible) {
        let _ = app.emit_to(crate::window::main_window::LABEL, "achaja://open-terminal", ());
    }
}

/// The window's Mute: nothing said aloud and no listening for the wake word.
#[tauri::command]
pub fn set_muted(app_state: StateRef, muted: bool) {
    achaja_core::voice::muted::set(&app_state.paths, muted);
    if let Some(bridge) = app_state.bridge() {
        bridge.muted.store(muted, Ordering::Relaxed);
    }
}

#[tauri::command]
pub fn repeat_last(app_state: StateRef) {
    if let Some(text) = achaja_core::json::read_text(&app_state.paths.state_file(state::LAST_VOICE)) {
        achaja_core::voice::speak::say_now(&app_state.paths, &text);
    }
}

#[tauri::command]
pub fn restart_listener(app_state: StateRef) {
    crate::host::listener::restart(&app_state);
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    crate::window::main_window::hide(&app);
}

#[tauri::command]
pub fn minimize_window(app: AppHandle) {
    crate::window::main_window::minimize(&app);
}

#[tauri::command]
pub fn tray_texts(app: AppHandle, app_state: StateRef, texts: crate::tray::Texts) {
    crate::tray::set_texts(&app, &texts, app_state.bridge().is_some_and(|bridge| bridge.paused()));
}

/// install_now: after closing, the downloaded version is installed and Achaja starts again.
#[tauri::command]
pub fn quit(app: AppHandle, app_state: StateRef, install_now: bool) -> Result<()> {
    quit_app(&app, &app_state, install_now);
    Ok(())
}

pub fn quit_app(app: &AppHandle, app_state: &AppState, install_now: bool) {
    crate::window::main_window::save_geometry(app, app_state);
    if crate::updater::ready() && (install_now || app_state.config().bool_or("app.update_install_on_quit", true)) {
        crate::updater::install_now(app, app_state, install_now); // exits the process
    }
    crate::host::shutdown::stop_everything(app_state);
    app.exit(0);
}
