//! What the listener checks between audio blocks: Claude's REC bar (it may start or stop
//! recording on its own), silence and length limits, conversation mode after a question,
//! "still working" reminders, the plan (reminders, timed commands, background jobs) and the
//! daily backup.

use rand::seq::IndexedRandom;

use super::control::{Ctl, Mode};
use crate::json::now;
use crate::plan::{jobs, store};
use crate::state::{self, FOLLOWUP, SPEECH_DONE};
use crate::voice::speak::say;

/// A question not answered within five minutes is no longer waited for.
const FOLLOWUP_SECONDS: f64 = 300.0;
/// Keys just sent change the screen; reading it sooner would see the old state.
const AFTER_INJECT_SECONDS: f64 = 2.5;
const LIMITS_EVERY_SECONDS: f64 = 300.0;
const PLAN_EVERY_SECONDS: f64 = 15.0;
const BACKUP_EVERY_SECONDS: f64 = 600.0;

pub struct Timers {
    pub last_sync: f64,
    pub last_reminder: f64,
    pub last_plan: f64,
    pub last_backup: f64,
    pub last_limits: f64,
}

impl Timers {
    pub fn new() -> Self {
        // the first backup check about a minute after the start
        Timers {
            last_sync: 0.0,
            last_reminder: 0.0,
            last_plan: 0.0,
            last_backup: now() - 540.0,
            last_limits: now() - 240.0,
        }
    }
}

/// Achaja asked a question (Stop hook) and has just finished saying it.
fn followup_ready(ctl: &Ctl) -> bool {
    let asked = state::at(ctl.paths, FOLLOWUP);
    if asked == 0.0 {
        return false;
    }
    if now() - asked > FOLLOWUP_SECONDS {
        state::clear(ctl.paths, FOLLOWUP);
        return false;
    }
    if state::at(ctl.paths, SPEECH_DONE) > asked && !state::speaking(ctl.paths) {
        state::clear(ctl.paths, FOLLOWUP);
        return true;
    }
    false
}

pub fn tick(ctl: &mut Ctl, timers: &mut Timers) {
    let now = now();
    sync_with_screen(ctl, timers, now);
    stop_on_silence(ctl, now);
    let auto_listen = ctl.config.bool_or("wake.auto_listen_after_question", true);
    if ctl.mode == Mode::Idle && auto_listen && !ctl.bridge.not_listening() && followup_ready(ctl) {
        ctl.start_recording("Achaja zadala pytanie - slucham odpowiedzi.");
    }
    remind_working(ctl, timers, now);
    // the plan's usage every 5 minutes, in its own thread (a web request); not into a recording
    if now - timers.last_limits >= LIMITS_EVERY_SECONDS && ctl.mode == Mode::Idle {
        timers.last_limits = now;
        let paths = ctl.paths.clone();
        std::thread::spawn(move || crate::tokens::guard::check_plan(&paths));
    }
    if now - timers.last_plan >= PLAN_EVERY_SECONDS {
        timers.last_plan = now;
        plan(ctl);
        if now - timers.last_backup >= BACKUP_EVERY_SECONDS {
            timers.last_backup = now;
            backup(ctl);
        }
    }
}

/// Claude may start or stop recording on its own; the REC bar on its screen tells.
fn sync_with_screen(ctl: &mut Ctl, timers: &mut Timers, now: f64) {
    let since_inject = ctl.last_inject.elapsed().as_secs_f64();
    let every = if ctl.mode == Mode::Recording { 1.0 } else { 2.0 };
    if !ctl.screen_sync || now - timers.last_sync < every || since_inject <= AFTER_INJECT_SECONDS {
        return;
    }
    timers.last_sync = now;
    let recording = ctl.recording_now();
    if ctl.mode == Mode::Recording && recording == Some(false) {
        ctl.to_idle("Claude zakonczyl nagrywanie (brak REC na ekranie).");
    } else if ctl.mode == Mode::Idle && recording == Some(true) {
        ctl.reset_free = true;
        ctl.mode = Mode::Recording;
        ctl.started = now;
        ctl.last_speech = now;
        state::stamp(ctl.paths, state::RECORDING);
        ctl.bridge
            .log("Claude nagrywa (wlaczone poza mna) - dolaczam. Stan: NAGRYWAM");
    }
}

/// Without a readable screen the limits Claude applies itself are assumed to have ended it.
fn stop_on_silence(ctl: &mut Ctl, now: f64) {
    let max_recording = ctl.config.f64_or("wake.max_recording_seconds", 110.0);
    let silence = ctl.config.f64_or("wake.silence_stop_seconds", 17.0);
    let too_long = now - ctl.started > max_recording;
    let too_quiet = now - ctl.started.max(ctl.last_speech) > silence;
    if ctl.mode == Mode::Recording && !ctl.screen_ok && (too_long || too_quiet) {
        ctl.to_idle("Cisza lub limit czasu - Claude sam zakonczyl nagrywanie.");
    }
}

/// "Still working" said now and then while Achaja works on a long command.
fn remind_working(ctl: &mut Ctl, timers: &mut Timers, now: f64) {
    let remind_after = ctl.config.f64_or("voice.working_reminder_after_seconds", 30.0);
    if ctl.mode != Mode::Idle || remind_after <= 0.0 {
        return;
    }
    let (work, since, _) = state::work(ctl.paths);
    let busy_for = now - since;
    let every = ctl.config.f64_or("voice.working_reminder_every_seconds", 60.0);
    let max = ctl.config.f64_or("voice.working_reminder_max_seconds", 900.0);
    let reminder_due = timers.last_reminder < since || now - timers.last_reminder >= every;
    let remind = work == "busy" && (remind_after..max).contains(&busy_for) && reminder_due;
    if !remind || state::speaking(ctl.paths) {
        return;
    }
    timers.last_reminder = now;
    let phrases = ctl.config.strs("voice.working_phrases");
    let phrase = phrases
        .choose(&mut rand::rng())
        .cloned()
        .unwrap_or_else(|| "Nadal pracuję.".into());
    say(ctl.paths, &phrase);
    ctl.bridge.log(&format!(
        "Achaja pracuje od {} s - przypomnienie glosowe.",
        busy_for as u64
    ));
}

fn backup(ctl: &Ctl) {
    if crate::backup::due(ctl.paths) {
        let _ = crate::process::spawn_self(&["backup", "auto"], &ctl.paths.data);
        ctl.bridge.log("Kopia zapasowa ustawien i danych (achaja backup auto).");
    }
}

/// A recurring job waits while the plan's limit or the daily cost is used up.
fn start_job(ctl: &Ctl, item: &store::Item) {
    let name = item.name.clone().unwrap_or_default();
    let paused = item
        .repeat
        .as_ref()
        .and_then(|_| crate::tokens::guard::jobs_paused_now(ctl.paths));
    if let Some(why) = paused {
        jobs::skipped(ctl.paths, item, &why);
        ctl.bridge.log(&format!("Zadanie w tle '{name}' pominiete: {why}"));
        return;
    }
    let started = jobs::start(ctl.paths, item);
    ctl.bridge.log(&format!("Zadanie w tle '{name}': {started}"));
}

fn plan(ctl: &mut Ctl) {
    let mut kinds = vec!["job"]; // background jobs always: they are a separate Claude session
    if ctl.mode == Mode::Idle {
        kinds.push("say"); // not into a recording
        if state::work(ctl.paths).0 == "idle" && !state::speaking(ctl.paths) {
            kinds.push("prompt"); // a command only when Achaja does nothing
        }
    }
    for due in store::take_due(ctl.paths, &kinds, None) {
        match due.kind.as_str() {
            "say" => {
                say(ctl.paths, &due.text);
                ctl.bridge.log(&format!("Przypomnienie: {}", due.text));
            }
            "job" => start_job(ctl, &due.item),
            _ => {
                ctl.submit(&format!("{} {}", crate::plan::SCHEDULED, due.text));
                ctl.bridge.log(&format!("Zaplanowane polecenie: {}", due.text));
            }
        }
    }
}
