//! Driving Claude Code's dictation. Space toggles recording, so the screen is read first: when
//! Claude already records, Space would stop it; in a choice dialog it could pick an option.

use std::time::{Duration, Instant};

use super::Bridge;
use crate::config::Config;
use crate::console::screen::{markers, parse, Markers, Screen};
use crate::json::now;
use crate::paths::Paths;
use crate::state::{self, CLEARED, RECORDING};
use crate::voice::playback::beep;

#[derive(PartialEq, Clone, Copy)]
pub enum Mode {
    Idle,
    Recording,
}

pub struct Ctl<'a> {
    pub paths: &'a Paths,
    pub config: Config,
    pub bridge: &'a Bridge,
    pub pid: u32,
    pub markers: Markers,
    pub screen_sync: bool,
    pub mode: Mode,
    pub started: f64,
    pub last_speech: f64,
    pub last_inject: Instant,
    pub screen_ok: bool,
    pub reset_free: bool,
}

// Beeps as (pitch Hz, length ms): a high one starts recording, a low long one is a problem.
const BEEP_START: (u32, u32) = (880, 120);
const BEEP_PROBLEM: (u32, u32) = (330, 300);
const BEEP_SENT: (u32, u32) = (1175, 120);
const BEEP_CANCELLED: (u32, u32) = (440, 300);
const BEEP_CLEARED: (u32, u32) = (660, 120);
/// How long Claude has to confirm /clear through its hook, and how often it is tried.
const CLEAR_WAIT: Duration = Duration::from_secs(5);
const CLEAR_ATTEMPTS: u32 = 2;
/// Claude needs a moment to show REC after Space.
const REC_WAIT: Duration = Duration::from_millis(2500);
/// Lines of the screen quoted in the log when recording did not start.
const TAIL_LINES: usize = 4;
const TAIL_CHARS: usize = 300;
/// Enough of the typed text to recognize it in Claude's input box.
const HEAD_CHARS: usize = 20;

fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

impl<'a> Ctl<'a> {
    pub fn new(paths: &'a Paths, config: Config, bridge: &'a Bridge, pid: u32) -> Self {
        let markers = markers(&config);
        let screen_sync = config.bool_or("wake.screen_sync", true);
        Ctl {
            paths,
            config,
            bridge,
            pid,
            markers,
            screen_sync,
            mode: Mode::Idle,
            started: 0.0,
            last_speech: 0.0,
            last_inject: Instant::now(),
            screen_ok: false,
            reset_free: false,
        }
    }

    pub fn beep(&self, (freq, ms): (u32, u32)) {
        if self.config.bool_or("wake.beep", true) {
            beep(freq, ms);
        }
    }

    pub fn press(&mut self, keys: &[&str]) -> bool {
        self.last_inject = Instant::now();
        let keys: Vec<String> = keys.iter().map(|key| key.to_string()).collect();
        match crate::console::write_keys(self.pid, &keys) {
            Ok(()) => true,
            Err(e) => {
                self.bridge.log(&format!("BLAD wstrzykiwania klawiszy: {e}"));
                false
            }
        }
    }

    pub fn screen(&self) -> Option<Screen> {
        if !self.screen_sync {
            return None;
        }
        crate::console::read_screen(self.pid, 0)
            .ok()
            .map(|lines| parse(&lines, &self.markers))
    }

    /// Claude records (from the "● REC" bar); None when the screen cannot be read.
    pub fn recording_now(&mut self) -> Option<bool> {
        let recording = self.screen().map(|screen| screen.rec);
        self.screen_ok = recording.is_some();
        recording
    }

    /// After Space Claude needs a moment to show REC; an unreadable screen counts as success.
    fn wait_for_recording(&mut self) -> bool {
        let until = Instant::now() + REC_WAIT;
        while Instant::now() < until {
            sleep(250);
            match self.screen().map(|screen| screen.rec) {
                None | Some(true) => return true,
                _ => {}
            }
        }
        false
    }

    fn enter_recording(&mut self, reason: &str) {
        self.mode = Mode::Recording;
        self.started = now();
        self.last_speech = now();
        state::stamp(self.paths, RECORDING); // other processes (mail) do not speak over it
        self.bridge.log(&format!("{reason} Stan: NAGRYWAM"));
    }

    pub fn start_recording(&mut self, reason: &str) {
        self.reset_free = true;
        self.bridge.set_heard("");
        let screen = self.screen();
        if screen.as_ref().is_some_and(|screen| screen.rec) {
            self.beep(BEEP_START);
            return self.enter_recording(&format!("{reason} Claude juz nagrywa - nie naciskam spacji."));
        }
        if screen.as_ref().is_some_and(|screen| screen.dialog) {
            self.beep(BEEP_PROBLEM);
            self.bridge.set_problem("dialog");
            return self.bridge.log(&format!(
                "{reason} Claude czeka na decyzje w oknie wyboru - nie nagrywam (zakladka Terminal)."
            ));
        }
        self.beep(BEEP_START);
        // ctrl+u clears the box: tap starts recording only in an empty box
        if !self.press(&["ctrl+u", "space"]) {
            return;
        }
        if !self.wait_for_recording() {
            return self.recording_failed(reason);
        }
        self.enter_recording(reason);
        super::replies::assign_claude_microphone(
            self.paths,
            self.bridge,
            self.pid,
            &self.config.str_or("wake.microphone", ""),
        );
    }

    /// Tells the window (it shows the Terminal tab) and logs the end of the screen.
    fn recording_failed(&mut self, reason: &str) {
        self.beep(BEEP_PROBLEM);
        self.bridge.set_problem("rec_failed");
        let lines: Vec<String> = self
            .screen()
            .map(|screen| {
                screen
                    .lines
                    .into_iter()
                    .filter(|line| !line.trim().is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let tail = lines[lines.len().saturating_sub(TAIL_LINES)..].join(" | ");
        self.bridge.log(&format!(
            "{reason} Claude nie wlaczyl nagrywania. Na ekranie: {}",
            crate::text::truncate_chars(&tail, TAIL_CHARS)
        ));
    }

    pub fn to_idle(&mut self, reason: &str) {
        self.mode = Mode::Idle;
        self.bridge.set_heard("");
        state::clear(self.paths, RECORDING);
        self.bridge.log(&format!("{reason} Stan: czekam na 'Achaja'"));
    }

    /// Recording: Space sends; Claude already stopped: the text waits in the box, Enter sends it.
    pub fn send(&mut self) {
        let key = if self.recording_now() == Some(false) {
            "enter"
        } else {
            "space"
        };
        self.press(&[key]);
        self.beep(BEEP_SENT);
        self.to_idle("Wyslano prompt.");
    }

    pub fn cancel(&mut self) {
        if self.recording_now() != Some(false) {
            self.press(&["esc"]); // Esc outside recording would interrupt Achaja's work
            sleep(400);
        }
        self.press(&["ctrl+u"]);
        self.beep(BEEP_CANCELLED);
        self.to_idle("Anulowano.");
    }

    /// Types and sends. Claude Code sometimes skips the first Enter after typed text, so the
    /// screen is checked and Enter pressed again when needed.
    pub fn submit(&mut self, text: &str) {
        let head: String = text.chars().take(HEAD_CHARS).collect();
        self.press(&["ctrl+u", &format!("text:{text}")]);
        let until = Instant::now() + Duration::from_secs(2);
        while Instant::now() < until {
            sleep(200);
            if self.screen().map_or(true, |screen| screen.input.contains(&head)) {
                break;
            }
        }
        sleep(500);
        self.press(&["enter"]);
        for _ in 0..2 {
            sleep(1000);
            match self.screen() {
                Some(screen) if !screen.input.is_empty() && screen.input.contains(&head) => {
                    self.bridge.log("Tekst nadal czeka w polu Claude - ponawiam Enter.");
                    self.press(&["enter"]);
                }
                _ => return,
            }
        }
    }

    /// /clear in the session, checked: Claude's SessionStart hook (source "clear") stamps
    /// state\cleared.json and marks the chat; without that stamp it is tried once more after Esc
    /// (a menu or a half-typed line may have taken the keys).
    pub fn new_conversation(&mut self) {
        let asked = now();
        for attempt in 1..=CLEAR_ATTEMPTS {
            if attempt > 1 || self.recording_now() != Some(false) {
                self.press(&["esc"]);
                sleep(400);
            }
            self.submit("/clear");
            if self.cleared_since(asked) {
                self.beep(BEEP_CLEARED);
                self.beep(BEEP_START);
                return self.to_idle("Nowa rozmowa (/clear).");
            }
            let input = self.screen().map(|screen| screen.input).unwrap_or_default();
            self.bridge.log(&format!(
                "/clear bez potwierdzenia (proba {attempt}), pole Claude: \"{input}\""
            ));
        }
        self.beep(BEEP_PROBLEM);
        self.to_idle("BLAD: Claude nie wyczyscil rozmowy (/clear).");
    }

    fn cleared_since(&self, asked: f64) -> bool {
        let until = Instant::now() + CLEAR_WAIT;
        while Instant::now() < until {
            if state::at(self.paths, CLEARED) >= asked {
                return true;
            }
            sleep(250);
        }
        false
    }
}
