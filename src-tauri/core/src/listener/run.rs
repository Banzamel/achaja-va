//! The listener loop: audio blocks from the microphone into Vosk — a grammar of the wake phrases
//! while idle (finished utterances only: partial results caught "haha", "ja ha"), the full
//! vocabulary while recording (the end word, "cancel", "new conversation") — plus the window's
//! requests and the periodic checks. Returns "closed" when the Claude session ended.

use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use serde_json::Value;

use super::control::{Ctl, Mode};
use super::dictation::{json, Dictation, Words};
use super::replies::{self, Clips};
use super::ticks::{tick, Timers};
use super::wake::{ends_with, wake_heard};
use super::{session, Bridge, Request};
use crate::config::{self, Config};
use crate::error::{AppError, Result};
use crate::json::now;
use crate::paths::Paths;
use crate::process::pid_alive;
use crate::state::{self, FOLLOWUP};
use crate::stt::vosk::{Model, Recognizer, Vosk};
use crate::voice::capture::Microphone;

const SAMPLE_RATE: f32 = 16000.0;
const BLOCK_WAIT: Duration = Duration::from_millis(500);
const MIC_RETRY_SECONDS: f64 = 5.0;

fn handle(ctl: &mut Ctl, request: Request) {
    match request {
        Request::Record if ctl.mode == Mode::Idle => {
            crate::voice::speak::request_stop(ctl.paths);
            state::clear(ctl.paths, FOLLOWUP);
            ctl.start_recording("Nagrywanie z przycisku.");
        }
        Request::Send if ctl.mode == Mode::Recording => ctl.send(),
        Request::Cancel if ctl.mode == Mode::Recording => ctl.cancel(),
        Request::Clear => ctl.new_conversation(),
        Request::Type(text) if !text.trim().is_empty() => {
            if ctl.mode == Mode::Recording {
                ctl.cancel();
            }
            // while Claude works it queues the message and sends it afterwards
            ctl.submit(&crate::text::squash(&text));
            ctl.bridge.log("Wyslano wiadomosc z okna czatu.");
        }
        Request::Keys(keys) => {
            let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
            ctl.press(&keys);
        }
        _ => {}
    }
}

/// The phrases said back to the wake word; the default only when none are configured at all.
fn wake_replies(config: &Config) -> Vec<String> {
    if config.get("voice.wake_replies").is_some() {
        return config.strs("voice.wake_replies");
    }
    let default_reply = if config.language() == "pl" { "Słucham." } else { "Yes?" };
    vec![default_reply.to_string()]
}

/// "word:confidence" of every word Vosk heard while idle (wake.debug).
fn log_heard_words(bridge: &Bridge, result: &Value) {
    let text = result["text"].as_str().unwrap_or("");
    if text.is_empty() {
        return;
    }
    let confidences: Vec<String> = result["result"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|word| {
            let confidence = word["conf"].as_f64().unwrap_or(0.0);
            format!("{}:{confidence:.2}", word["word"].as_str().unwrap_or(""))
        })
        .collect();
    bridge.log(&format!("  czuwanie: {text}  ({})", confidences.join(" ")));
}

struct Listener<'a> {
    paths: &'a Paths,
    bridge: &'a Bridge,
    config: Config,
    words: Words,
    ctl: Ctl<'a>,
    timers: Timers,
    wake: Recognizer,
    dictation: Dictation,
    mic: Microphone,
    audio: Receiver<Vec<i16>>,
    mic_retry: f64,
    replies: Vec<String>,
    clips: Clips,
    shown: String,
}

pub fn run(paths: &Paths, bridge: &Bridge, resume: bool) -> Result<&'static str> {
    let config = config::load(paths)?;
    let model_dir = config::model_dir(paths, &config);
    if !model_dir.is_dir() {
        return Err(AppError::msg(format!(
            "Brak modelu mowy {} - pobierz go w ustawieniach (Ogolne).",
            model_dir.display()
        )));
    }
    let vosk = Vosk::load(&crate::stt::library(paths))?;
    let model = Model::new(&vosk, &model_dir)?;
    let words = Words::new(&config);
    let mut grammar = words.wake.clone();
    grammar.push("[unk]".into());
    let wake = Recognizer::new(&model, SAMPLE_RATE, Some(&serde_json::to_string(&grammar)?))?;
    wake.set_words(true); // per-word confidence: rejects "haha", "ja ha"
    let dictation = Dictation::new(Recognizer::new(&model, SAMPLE_RATE, None)?);
    state::clear(paths, FOLLOWUP);
    let pid = session::attach_or_launch(paths, &config, bridge, resume)?;
    bridge.pid.store(pid, std::sync::atomic::Ordering::Relaxed);
    session::start_background(paths, &config, bridge);
    let (sender, audio) = channel();
    let wanted = config.str_or("wake.microphone", "");
    if !wanted.is_empty() && !crate::voice::devices::input_exists(&wanted) {
        bridge.log(&format!("Nie znaleziono mikrofonu '{wanted}' - uzywam domyslnego."));
    }
    let replies = wake_replies(&config);
    let clips = replies::prepare(paths, &config, bridge.sender(), replies.clone());
    let mut listener = Listener {
        paths,
        bridge,
        ctl: Ctl::new(paths, config.clone(), bridge, pid),
        config,
        words,
        timers: Timers::new(),
        wake,
        dictation,
        mic: Microphone::new(&wanted, sender),
        audio,
        mic_retry: 0.0,
        replies,
        clips,
        shown: String::new(),
    };
    listener.listen(pid)
}

impl Listener<'_> {
    fn listen(&mut self, pid: u32) -> Result<&'static str> {
        self.bridge.log("Stan: czekam na 'Achaja'");
        while !self.bridge.stopped() {
            // a timeout or a closed microphone: no block, but the checks still run
            let chunk = self.audio.recv_timeout(BLOCK_WAIT).ok();
            if !pid_alive(pid) {
                self.bridge.log("Okno Achai zostalo zamkniete - koncze nasluch.");
                let ending = crate::console::ending(pid).unwrap_or_default();
                if !ending.is_empty() {
                    self.bridge.log(&format!("Sesja Claude zakonczyla sie: {ending}"));
                }
                self.bridge.set_ended(&ending);
                return Ok("closed");
            }
            self.sync_microphone();
            for request in self.bridge.take_requests() {
                handle(&mut self.ctl, request);
            }
            self.show_state();
            tick(&mut self.ctl, &mut self.timers);
            self.reset_dictation_if_asked();
            let Some(chunk) = chunk else { continue };
            if self.ctl.mode == Mode::Idle {
                self.on_idle_block(&chunk);
            } else {
                self.on_recording_block(&chunk);
            }
        }
        Ok("stopped")
    }

    /// Pausing releases the microphone: Bluetooth headsets go back to stereo (music, games);
    /// recording from the button during a pause opens it for a while.
    fn sync_microphone(&mut self) {
        let idle = self.ctl.mode == Mode::Idle;
        let need_mic = !self.bridge.not_listening() || !idle;
        if idle && self.mic.device_changed() {
            self.mic.close(); // reopened below on the wanted microphone, or the default without it
            self.bridge.log("Zmiana mikrofonu - przelaczam.");
        }
        if need_mic == self.mic.is_open() || now() < self.mic_retry {
            return;
        }
        if !need_mic {
            self.mic.close();
            self.bridge
                .log("Nasluch wstrzymany - mikrofon zwolniony (sluchawki graja normalnie).");
            return;
        }
        while self.audio.try_recv().is_ok() {}
        self.wake.reset();
        match self.mic.open() {
            Ok(()) => self
                .bridge
                .log(&format!("Nasluch wznowiony - mikrofon otwarty ({}).", self.mic.name)),
            Err(e) => {
                self.mic_retry = now() + MIC_RETRY_SECONDS;
                self.bridge.log(&format!("BLAD mikrofonu: {e}"));
            }
        }
    }

    fn show_state(&mut self) {
        let label = if self.ctl.mode == Mode::Recording {
            "recording"
        } else {
            "idle"
        };
        if label != self.shown {
            self.shown = label.to_string();
            self.bridge.set_state(label);
        }
    }

    fn reset_dictation_if_asked(&mut self) {
        if std::mem::take(&mut self.ctl.reset_free) {
            self.dictation.reset();
        }
    }

    fn on_idle_block(&mut self, chunk: &[i16]) {
        if self.bridge.not_listening() || !self.wake.accept(chunk) {
            return;
        }
        let result = json(&self.wake.result());
        if self.words.debug {
            log_heard_words(self.bridge, &result);
        }
        let words = &self.words;
        if !wake_heard(&result, &words.wake, words.wake_confidence, words.isolated) {
            return;
        }
        crate::voice::speak::request_stop(self.paths);
        state::clear(self.paths, FOLLOWUP);
        self.bridge.set_state("wake");
        self.shown.clear(); // after the reply the state is shown again, also if recording fails
        replies::reply(self.paths, &self.config, self.bridge, &self.replies, &self.clips);
        while self.audio.try_recv().is_ok() {} // what the microphone heard during the reply goes
        self.ctl.start_recording("Uslyszalem Achaje.");
        self.reset_dictation_if_asked();
    }

    fn on_recording_block(&mut self, chunk: &[i16]) {
        let Some(text) = self.dictation.heard(chunk, &self.words, &mut self.ctl) else {
            return;
        };
        self.ctl.last_speech = now();
        self.bridge.set_heard(&text);
        self.bridge.log(&format!("  slysze: {text}"));
        let words = &self.words;
        if ends_with(&text, &words.ends, words.end_match) {
            self.ctl.send();
        } else if words.cancel.contains(&text) {
            self.ctl.cancel();
        } else if words.clear.contains(&text) {
            self.ctl.new_conversation();
        }
    }
}
