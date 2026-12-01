//! A thread watching what happens around the window: another start asking to show it (or its
//! settings), config.json saved by the Settings view or an editor (the listener restarts), the
//! console window when Claude asks for approval, a closed Claude session (it comes back with the
//! same conversation), an update asked for by voice, and the update checks.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use achaja_core::config::Config;
use achaja_core::json::{mtime, now};
use achaja_core::listener::Bridge;
use achaja_core::state::{self, SETTINGS_FLAG, SHOW_FLAG, UPDATE_REQUEST};
use tauri::AppHandle;

use super::state::AppState;

const TICK: Duration = Duration::from_millis(400);
/// Seconds between looks for a call in another program.
const CALL_CHECK_EVERY: f64 = 3.0;
/// The first update check waits until the start has settled (seconds).
const FIRST_UPDATE_CHECK: f64 = 20.0;
const UPDATE_CHECK_EVERY: f64 = 15.0 * 60.0;
/// A closed session is started again at most this often (seconds).
const RESTART_GAP: f64 = 30.0;
/// "What's new" waits a moment so the voice is ready (seconds after the start).
const ANNOUNCE_AFTER: f64 = 4.0;
/// Seconds between looks whether Achaja's own Claude account has been signed in.
const LOGIN_CHECK_EVERY: f64 = 5.0;

struct Memory {
    config_mtime: f64,
    hidden_once: u32,
    auto_shown: bool,
    next_update: f64,
    announced: bool,
    started: f64,
    next_call_check: f64,
    /// Achaja's own account is signed in (true when it uses the terminal's account).
    logged_in: bool,
    next_login_check: f64,
    /// What the window last told the background processes (notice.rs): in front or not.
    in_front: Option<bool>,
    /// Sessions in a row that ended right after their start (listener::recovery).
    quick_ends: u32,
    /// The last reason shown for a closed session: said once, not on every restart.
    last_reason: String,
}

pub fn spawn(app: AppHandle, app_state: Arc<AppState>) {
    std::thread::spawn(move || {
        let mut memory = Memory {
            config_mtime: mtime(&app_state.paths.config()),
            hidden_once: 0,
            auto_shown: false,
            next_update: now() + FIRST_UPDATE_CHECK,
            announced: false,
            started: now(),
            next_call_check: 0.0,
            logged_in: !achaja_core::claude::account_dir::in_use(&app_state.paths),
            next_login_check: 0.0,
            in_front: None,
            quick_ends: 0,
            last_reason: String::new(),
        };
        while !app_state.quitting() {
            tick(&app, &app_state, &mut memory);
            std::thread::sleep(TICK);
        }
    });
}

/// A call in another program (Teams, Zoom, Meet...) makes Achaja busy until it ends.
fn follow_calls(app_state: &AppState, memory: &mut Memory) {
    if now() < memory.next_call_check || !app_state.config().bool_or("app.busy_on_calls", true) {
        return;
    }
    memory.next_call_check = now() + CALL_CHECK_EVERY;
    let call = achaja_core::voice::calls::in_use();
    match achaja_core::voice::busy::follow_call(&app_state.paths, call.as_deref()) {
        Some(true) => app_state.note("@busy_call"),
        Some(false) => app_state.note("@busy_call_end"),
        None => {}
    }
}

/// Another start asked this window to show itself or its settings.
fn answer_other_start(app: &AppHandle, app_state: &AppState) {
    let paths = &app_state.paths;
    if paths.state_file(SHOW_FLAG).exists() {
        state::clear(paths, SHOW_FLAG);
        crate::window::main_window::show(app);
    }
    if paths.state_file(SETTINGS_FLAG).exists() {
        state::clear(paths, SETTINGS_FLAG);
        crate::window::open_settings(app);
    }
}

/// config.json changed on disk: the new settings are taken and the listener restarts. Another
/// Claude account needs the whole window started again (every child inherits the account).
fn reload_config(app: &AppHandle, app_state: &Arc<AppState>, memory: &mut Memory) {
    let paths = &app_state.paths;
    let modified = mtime(&paths.config());
    if modified == memory.config_mtime {
        return;
    }
    memory.config_mtime = modified;
    let Ok(config) = achaja_core::config::load(paths) else {
        return;
    };
    if achaja_core::claude::account_dir::changed(paths, &config) {
        app_state.log("Zmiana konta Claude Achai - uruchamiam Achaje ponownie.");
        crate::window::main_window::save_geometry(app, app_state);
        super::shutdown::stop_everything(app_state);
        app.restart();
    }
    if let Ok(mut current) = app_state.config.write() {
        *current = config.clone();
    }
    app_state.note("@config_changed");
    restart_mail(app_state, &config);
    super::listener::restart(app_state);
}

/// Achaja's own account was just signed in (in the terminal from the Claude tab): the session,
/// which started without a login, starts again on it.
fn follow_login(app_state: &Arc<AppState>, memory: &mut Memory) {
    if memory.logged_in || now() < memory.next_login_check {
        return;
    }
    memory.next_login_check = now() + LOGIN_CHECK_EVERY;
    if !achaja_core::claude::account::account().logged_in {
        return;
    }
    memory.logged_in = true;
    app_state.note("@claude_logged_in");
    super::listener::restart_session(app_state);
}

/// A closed session comes back; one that keeps ending at once comes back more carefully (a new
/// conversation, then without the extras), and the chat says what its screen said last.
fn restart_closed(app_state: &Arc<AppState>, bridge: &Bridge, memory: &mut Memory) {
    use achaja_core::listener::recovery;
    let (lived, ending) = bridge.ended().unwrap_or((f64::MAX, String::new()));
    memory.quick_ends = if lived < recovery::QUICK_END {
        memory.quick_ends + 1
    } else {
        0
    };
    let level = recovery::level(memory.quick_ends);
    let reason = recovery::reason(&ending);
    if reason != memory.last_reason || reason.is_empty() {
        memory.last_reason = reason.clone();
        if recovery::broken_install(&ending) {
            app_state.note("@claude_broken");
        } else {
            app_state.note(match level {
                0 => "@st_closed",
                recovery::NEW_CONVERSATION => "@st_closed_new",
                _ => "@st_closed_plain",
            });
            if level > 0 && !reason.is_empty() {
                app_state.note(&format!("Claude: {reason}"));
            }
        }
    }
    super::listener::start_at(app_state, true, level);
}

/// Shows Claude's console while it waits for an approval (when the settings ask for it), hides
/// it again after.
fn follow_console(app_state: &AppState, bridge: &Bridge, pid: u32, config: &Config, memory: &mut Memory) {
    // a session from the previous start may have been visible: hidden once after attaching
    if bridge.hidden && memory.hidden_once != pid {
        memory.hidden_once = pid;
        achaja_core::console::set_visible(pid, false);
    }
    let (work, _, kind) = state::work(&app_state.paths);
    let waiting = work == "waiting" && kind == "permission_prompt";
    if waiting && !memory.auto_shown && config.bool_or("app.show_console_on_prompt", false) {
        if !achaja_core::console::is_visible(pid) {
            achaja_core::console::set_visible(pid, true);
            memory.auto_shown = true;
            app_state.note("@wait_note");
        }
    } else if memory.auto_shown && !waiting && bridge.hidden {
        achaja_core::console::set_visible(pid, false);
        memory.auto_shown = false;
    }
}

/// The update asked for by voice, "what's new" once after an update, and the regular checks.
fn follow_updates(app: &AppHandle, app_state: &Arc<AppState>, config: &Config, memory: &mut Memory) {
    let paths = &app_state.paths;
    if paths.state_file(UPDATE_REQUEST).exists() {
        state::clear(paths, UPDATE_REQUEST);
        crate::updater::check(app.clone(), app_state.clone(), true, true);
    }
    if !memory.announced && now() - memory.started > ANNOUNCE_AFTER {
        memory.announced = true;
        if let Some((spoken, note)) = achaja_core::update::whats_new(paths, app_state.lang()) {
            app_state.note(&note);
            achaja_core::voice::speak::say(paths, &spoken);
        }
    }
    if config.bool_or("app.update_check", true) && now() >= memory.next_update {
        memory.next_update = now() + UPDATE_CHECK_EVERY;
        crate::updater::check(app.clone(), app_state.clone(), false, false);
    }
}

fn tick(app: &AppHandle, app_state: &Arc<AppState>, memory: &mut Memory) {
    follow_calls(app_state, memory);
    answer_other_start(app, app_state);
    reload_config(app, app_state, memory);
    follow_login(app_state, memory);

    let config = app_state.config();
    let bridge = app_state.bridge();
    if let (Some(pid), Some(bridge)) = (app_state.claude_pid(), bridge.as_ref()) {
        follow_console(app_state, bridge, pid, &config, memory);
    }

    // a closed or killed session comes back, but not more often than every RESTART_GAP
    let closed = bridge.as_ref().is_some_and(|bridge| bridge.state() == "closed");
    let since_start = now() - app_state.last_start.lock().map(|at| *at).unwrap_or(0.0);
    if closed && config.bool_or("app.restart_closed_session", true) && since_start > RESTART_GAP {
        if let Some(bridge) = bridge.as_ref() {
            restart_closed(app_state, bridge, memory);
        }
    }

    follow_updates(app, app_state, &config, memory);
    app_state
        .visible
        .store(crate::window::main_window::is_visible(app), Ordering::Relaxed);
    let in_front = crate::window::main_window::is_in_front(app);
    if memory.in_front != Some(in_front) {
        memory.in_front = Some(in_front);
        achaja_core::notice::set_on_screen(&app_state.paths, in_front);
    }
}

/// Settings turn mail on or off: the watcher follows.
fn restart_mail(app_state: &AppState, config: &Config) {
    let paths = &app_state.paths;
    achaja_core::mail::stop_watch(paths);
    if config.bool_or("mail.enabled", false) && !achaja_core::mail::accounts::accounts(config, false).is_empty() {
        let _ = achaja_core::process::spawn_self(&["mail", "watch"], &paths.data);
    }
}
