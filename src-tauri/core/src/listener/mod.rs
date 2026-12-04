//! The listener: wake word -> Claude Code's own dictation (voice tap mode) -> end word -> send.
//! Vosk recognizes ONLY the control words (small model, offline); the prompt itself is
//! transcribed by Claude Code. Keys go straight into the hidden Claude console, so it never
//! needs focus. It runs in a thread of the window and talks to it through the Bridge.

mod control;
mod dictation;
pub mod recovery;
mod replies;
mod run;
mod send;
mod session;
mod ticks;
pub mod wake;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::Mutex;

pub use run::run;

/// What the window asks the listener to do (buttons, the chat box, the Terminal tab's keys).
#[derive(Debug, Clone)]
pub enum Request {
    Record,
    Send,
    Cancel,
    Clear,
    Type(String),
    Keys(Vec<String>),
}

pub type Sink = std::sync::Arc<dyn Fn(String) + Send + Sync>;

pub struct Bridge {
    pub stop: AtomicBool,
    pub paused: AtomicBool,
    /// Mute (voice/muted.rs): the wake word is not listened for either.
    pub muted: AtomicBool,
    pub hidden: bool,
    pub pid: AtomicU32,
    /// "start", "idle", "recording", "wake", "closed", "error".
    pub state: Mutex<String>,
    /// What Vosk hears while recording (shown live until Claude's box has the text).
    pub heard: Mutex<String>,
    /// "dialog" / "rec_failed" / "send_failed": the window then shows the Terminal tab.
    pub problem: Mutex<Option<String>>,
    /// How carefully the session is started after it kept ending (recovery.rs).
    pub level: AtomicU8,
    started: f64,
    /// The session ended: seconds after this listener started, and why (its last screen).
    ended: Mutex<Option<(f64, String)>>,
    requests: Mutex<VecDeque<Request>>,
    sink: Sink,
}

impl Bridge {
    pub fn new(hidden: bool, paused: bool, sink: Sink) -> Self {
        Bridge {
            stop: AtomicBool::new(false),
            paused: AtomicBool::new(paused),
            muted: AtomicBool::new(false),
            hidden,
            pid: AtomicU32::new(0),
            state: Mutex::new("start".into()),
            heard: Mutex::new(String::new()),
            problem: Mutex::new(None),
            level: AtomicU8::new(0),
            started: crate::json::now(),
            ended: Mutex::new(None),
            requests: Mutex::new(VecDeque::new()),
            sink,
        }
    }

    /// A log line with the time, to the window's Log tab.
    pub fn log(&self, line: &str) {
        (self.sink)(format!("{} {line}", chrono::Local::now().format("%H:%M:%S")));
    }

    pub fn sender(&self) -> Sink {
        self.sink.clone()
    }

    pub fn request(&self, request: Request) {
        if let Ok(mut queue) = self.requests.lock() {
            queue.push_back(request);
        }
    }

    fn take_requests(&self) -> Vec<Request> {
        self.requests
            .lock()
            .map(|mut queue| queue.drain(..).collect())
            .unwrap_or_default()
    }

    pub fn set_state(&self, value: &str) {
        if let Ok(mut state) = self.state.lock() {
            *state = value.to_string();
        }
    }

    pub fn state(&self) -> String {
        self.state.lock().map(|state| state.clone()).unwrap_or_default()
    }

    pub fn set_heard(&self, text: &str) {
        if let Ok(mut heard) = self.heard.lock() {
            *heard = text.to_string();
        }
    }

    pub fn heard(&self) -> String {
        self.heard.lock().map(|heard| heard.clone()).unwrap_or_default()
    }

    pub fn set_problem(&self, problem: &str) {
        if let Ok(mut slot) = self.problem.lock() {
            *slot = Some(problem.to_string());
        }
    }

    pub fn take_problem(&self) -> Option<String> {
        self.problem.lock().ok().and_then(|mut slot| slot.take())
    }

    pub fn set_ended(&self, reason: &str) {
        if let Ok(mut slot) = self.ended.lock() {
            *slot = Some((crate::json::now() - self.started, reason.to_string()));
        }
    }

    pub fn ended(&self) -> Option<(f64, String)> {
        self.ended.lock().ok().and_then(|slot| slot.clone())
    }

    pub fn level(&self) -> u8 {
        self.level.load(Ordering::Relaxed)
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    pub fn paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    /// Paused or muted: the microphone is closed and the wake word is not listened for (a
    /// recording started from the button still works).
    pub fn not_listening(&self) -> bool {
        self.paused() || self.muted.load(Ordering::Relaxed)
    }

    pub fn pid(&self) -> u32 {
        self.pid.load(Ordering::Relaxed)
    }
}
