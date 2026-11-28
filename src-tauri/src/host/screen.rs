//! A thread reading the hidden Claude console every moment: recording, the dictated text, the
//! activity line and choice dialogs (with the buffer's history while the Terminal tab is open).

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use achaja_core::console::screen::{markers, parse};

use super::state::AppState;

const HISTORY: i16 = 300;
/// Reading the console often while the window is visible, rarely while it is hidden.
const VISIBLE_PAUSE: Duration = Duration::from_millis(350);
const HIDDEN_PAUSE: Duration = Duration::from_millis(1500);

pub fn spawn(app_state: Arc<AppState>) {
    std::thread::spawn(move || {
        while !app_state.quitting() {
            let marks = markers(&app_state.config());
            let screen = app_state.claude_pid().and_then(|pid| {
                let history = if app_state.term_open.load(Ordering::Relaxed) {
                    HISTORY
                } else {
                    0
                };
                achaja_core::console::read_screen(pid, history)
                    .ok()
                    .map(|lines| parse(&lines, &marks))
            });
            if let Ok(mut current) = app_state.screen.lock() {
                *current = screen;
            }
            let pause = if app_state.visible.load(Ordering::Relaxed) {
                VISIBLE_PAUSE
            } else {
                HIDDEN_PAUSE
            };
            std::thread::sleep(pause);
        }
    });
}
