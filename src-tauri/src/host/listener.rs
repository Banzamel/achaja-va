//! The listener thread: started at launch, again after a settings change (attaching to the same
//! Claude session) and when the session was closed (continuing the same conversation).

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

use achaja_core::listener::{self, Bridge};

use super::state::AppState;

/// How long stopping waits for the listener thread to end.
const STOP_WAIT: Duration = Duration::from_secs(3);

pub fn start(app_state: &Arc<AppState>, resume: bool) {
    start_at(app_state, resume, 0);
}

/// Starts the listener with the session start level of listener::recovery.
pub fn start_at(app_state: &Arc<AppState>, resume: bool, level: u8) {
    if app_state.no_listener {
        app_state.log("Nasluch wylaczony (ACHAJA_NO_LISTENER).");
        return;
    }
    let paused = app_state.bridge().map(|bridge| bridge.paused()).unwrap_or(false);
    let hidden = app_state.config().bool_or("app.hide_console", true);
    let feed = app_state.clone();
    let bridge = Arc::new(Bridge::new(
        hidden,
        paused,
        Arc::new(move |line: String| feed.log_line(line)),
    ));
    bridge.level.store(level, Ordering::Relaxed);
    let muted = achaja_core::voice::muted::is_muted(&app_state.paths);
    bridge.muted.store(muted, Ordering::Relaxed);
    if let Ok(mut current) = app_state.bridge.write() {
        *current = Some(bridge.clone());
    }
    if let Ok(mut last_start) = app_state.last_start.lock() {
        *last_start = achaja_core::json::now();
    }
    let paths = app_state.paths.clone();
    let handle = std::thread::spawn(move || match listener::run(&paths, &bridge, resume) {
        Ok("closed") => bridge.set_state("closed"),
        Ok(_) => {}
        Err(error) => {
            bridge.log(&format!("BLAD: {error}"));
            bridge.set_state("error");
        }
    });
    if let Ok(mut listener) = app_state.listener.lock() {
        *listener = Some(handle);
    }
}

pub fn stop(app_state: &AppState) {
    if let Some(bridge) = app_state.bridge() {
        bridge.stop.store(true, Ordering::Relaxed);
    }
    let handle = app_state.listener.lock().ok().and_then(|mut listener| listener.take());
    if let Some(handle) = handle {
        let deadline = Instant::now() + STOP_WAIT;
        while !handle.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Attaches again to the same Claude session when it still runs.
pub fn restart(app_state: &Arc<AppState>) {
    stop(app_state);
    start(app_state, true);
}

/// A new Claude session in the same conversation: what the session loads only at its start
/// (the servers of .mcp.json, their secrets) takes effect.
pub fn restart_session(app_state: &Arc<AppState>) {
    stop(app_state);
    let last = achaja_core::state::read(&app_state.paths, achaja_core::state::LISTENER);
    if let Some(pid) = last["claude_pid"]
        .as_u64()
        .map(|pid| pid as u32)
        .filter(|pid| *pid != 0)
    {
        achaja_core::process::kill_tree(pid);
    }
    start(app_state, true);
}
