//! The reply to the wake word ("Słucham.") — prepared in the background as trimmed clips kept
//! in memory, played to the end before recording starts, so it never lands in the prompt — and
//! giving claude.exe the configured microphone (Windows needs it to be recording at that moment,
//! and remembers the choice for the program).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rand::seq::IndexedRandom;
use serde_json::json;

use super::Bridge;
use crate::config::Config;
use crate::paths::Paths;
use crate::voice::clip::{trim_silence, Clip};

pub type Clips = Arc<Mutex<Vec<Clip>>>;

/// Quieter than this at the ends of a clip counts as silence and is cut.
const SILENCE: f32 = 0.01;
/// Speech ordered right after the last stop request would be skipped by it.
const AFTER_STOP: Duration = Duration::from_millis(150);
const SPEAK_TIMEOUT: Duration = Duration::from_secs(15);
/// Windows assigns a device only to a program that is recording, which takes claude a moment.
const ASSIGN_DELAY: Duration = Duration::from_millis(1500);

pub fn prepare(paths: &Paths, config: &Config, log: super::Sink, phrases: Vec<String>) -> Clips {
    let clips: Clips = Arc::new(Mutex::new(Vec::new()));
    let (out, paths, voice, rate) = (
        clips.clone(),
        paths.clone(),
        config.str_or("voice.tts_voice", "pl-PL-ZofiaNeural"),
        config.str_or("voice.rate", "+0%"),
    );
    std::thread::spawn(move || {
        for text in phrases {
            match crate::tts::synth_cached(&paths, &text, &voice, &rate)
                .and_then(|mp3| crate::voice::playback::decode(&mp3))
            {
                Ok(clip) => {
                    if let Ok(mut ready) = out.lock() {
                        ready.push(trim_silence(&clip, SILENCE));
                    }
                }
                Err(e) => log(format!(
                    "{} Nie udalo sie przygotowac odpowiedzi '{text}': {e}",
                    chrono::Local::now().format("%H:%M:%S")
                )),
            }
        }
    });
    clips
}

/// Says the reply and waits for its end: the clip on a local output, otherwise `achaja speak`.
pub fn reply(paths: &Paths, config: &Config, bridge: &Bridge, phrases: &[String], clips: &Clips) {
    if crate::voice::muted::is_muted(paths) {
        return;
    }
    let out = crate::voice::outputs::current(paths, config);
    let clip = clips
        .lock()
        .ok()
        .and_then(|ready| ready.choose(&mut rand::rng()).cloned());
    if let (Some(clip), "local") = (clip, out.kind.as_str()) {
        match crate::voice::playback::play_clip(&clip, &out.device) {
            Ok(()) => return,
            Err(e) => bridge.log(&format!("Nie udalo sie odtworzyc odpowiedzi: {e}")),
        }
    }
    let Some(text) = phrases.choose(&mut rand::rng()) else {
        return;
    };
    std::thread::sleep(AFTER_STOP);
    let child = crate::process::hidden(&paths.exe)
        .args(["speak", text])
        .current_dir(&paths.data)
        .spawn();
    let Ok(mut child) = child else {
        return;
    };
    let deadline = Instant::now() + SPEAK_TIMEOUT;
    while Instant::now() < deadline {
        if child.try_wait().ok().flatten().is_some() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    bridge.log("Odpowiedz na wybudzenie trwala za dlugo - nagrywam bez niej.");
}

pub fn assign_claude_microphone(paths: &Paths, bridge: &Bridge, pid: u32, mic: &str) {
    let flag = paths.state_file("claude_mic.json");
    if mic.is_empty() || crate::json::read_value(&flag)["mic"].as_str() == Some(mic) {
        return;
    }
    let (mic, flag, log) = (mic.to_string(), flag.clone(), bridge.sender());
    std::thread::spawn(move || {
        std::thread::sleep(ASSIGN_DELAY);
        let stamp = chrono::Local::now().format("%H:%M:%S");
        match crate::audio_routing::assign(pid, "input", &mic) {
            Ok(_) => {
                let _ = crate::json::write_json(&flag, &json!({"mic": mic}));
                log(format!("{stamp} Przypisano mikrofon '{mic}' do claude.exe (na stale)."));
            }
            Err(e) => log(format!("{stamp} Nie udalo sie przypisac mikrofonu do claude.exe: {e}")),
        }
    });
}
