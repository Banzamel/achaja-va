//! Sending a dictated prompt after the end word, checked: Space stops Claude's recording (tap
//! mode hands the text over itself), Enter sends what is typed. Claude's UserPromptSubmit hook
//! stamps the turn's start; without that stamp the text may still wait in Claude's box (Enter sends
//! it) or be gone - then the window says so instead of nothing happening.

use std::time::{Duration, Instant};

use super::control::{Ctl, BEEP_PROBLEM, BEEP_SENT};
use crate::json::now;
use crate::state;
use crate::tokens::transcript::TURN;

/// Claude turns the recording into text first: a few seconds for the hook to fire.
const TAKEN_WAIT: Duration = Duration::from_secs(8);
const STEP: Duration = Duration::from_millis(250);
/// Enough of Claude's input box for the log.
const INPUT_CHARS: usize = 120;

impl Ctl<'_> {
    pub fn send(&mut self) {
        let asked = now();
        // Space stops Claude's recording (also when the screen cannot be read), Enter sends typed text
        let key = if self.recording_now() == Some(false) {
            "enter"
        } else {
            "space"
        };
        self.press(&[key]);
        self.beep(BEEP_SENT);
        if self.taken_since(asked) {
            return self.to_idle("Wyslano prompt.");
        }
        let waiting = self
            .screen()
            .map(|screen| screen.input.trim().to_string())
            .unwrap_or_default();
        if !waiting.is_empty() {
            self.bridge.log("Polecenie czeka w polu Claude - naciskam Enter.");
            self.press(&["enter"]);
            if self.taken_since(asked) {
                return self.to_idle("Wyslano prompt.");
            }
        }
        let shown: String = waiting.chars().take(INPUT_CHARS).collect();
        self.beep(BEEP_PROBLEM);
        self.bridge.set_problem("send_failed");
        // what Claude shows says why (an error of its dictation, a dialog, a restart)
        let tail = self.screen_tail();
        self.to_idle(&format!(
            "BLAD: Claude nie przyjal polecenia ({key}, brak potwierdzenia z hooka), pole Claude: '{shown}'. Na ekranie: {tail}."
        ));
    }

    /// Claude's hook stamped a turn after `asked` (the prompt reached it; a quick answer may
    /// already have made the session idle again, so the stamp counts, not the state).
    fn taken_since(&self, asked: f64) -> bool {
        let until = Instant::now() + TAKEN_WAIT;
        while Instant::now() < until {
            if state::at(self.paths, TURN) >= asked {
                return true;
            }
            std::thread::sleep(STEP);
        }
        false
    }
}
