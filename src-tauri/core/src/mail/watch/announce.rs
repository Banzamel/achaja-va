//! Speaking the mail report: when something to announce arrived or at the digest times, but
//! never in quiet hours and never while the user talks to Achaja (speech, recording, an awaited
//! answer, work in progress).

use std::sync::Arc;
use std::time::Duration;

use chrono::{NaiveTime, Timelike};
use serde_json::{json, Value};

use super::Ctx;
use crate::json::{now, read_json, write_json};
use crate::mail::log;
use crate::mail::report::{report, ReportOptions};
use crate::state::user_busy;

/// How often the announcer looks for something to say.
const TICK: Duration = Duration::from_secs(3);
/// How many important senders the spoken report names.
const REPORT_NAMES: usize = 3;
/// How much of a spoken text goes into watch.log.
const LOGGED_CHARS: usize = 400;

fn clock(text: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(text.trim(), "%H:%M").ok()
}

/// "22:00-07:00": inside the range (across midnight too); an empty or broken spec never is.
pub fn inside(spec: &str, now: NaiveTime) -> bool {
    let Some((from, to)) = spec.split_once('-') else {
        return false;
    };
    let (Some(start), Some(end)) = (clock(from), clock(to)) else {
        return false;
    };
    if start <= end {
        start <= now && now < end
    } else {
        now >= start || now < end
    }
}

/// A digest time passed today that was not reported yet (each time once a day).
fn digest_due(times: &[String], state: &mut Value) -> bool {
    let today = chrono::Local::now().date_naive().to_string();
    let now = chrono::Local::now().time().with_nanosecond(0).unwrap_or_default();
    for time in times {
        let passed = clock(time).is_some_and(|at| now >= at);
        let reported_today = state["digests"][time].as_str() == Some(today.as_str());
        if passed && !reported_today {
            if !state["digests"].is_object() {
                state["digests"] = json!({});
            }
            state["digests"][time] = json!(today);
            return true;
        }
    }
    false
}

/// The queued texts and whether a report is wanted; the queue is left empty.
fn take_pending(ctx: &Ctx, digest_pending: bool) -> Option<(Vec<String>, bool)> {
    let mut pending = ctx.pending.lock().ok()?;
    let taken = (std::mem::take(&mut pending.texts), pending.report || digest_pending);
    pending.report = false;
    Some(taken)
}

/// The report of the mail logged since `last` (old mail of a backlog scan left out), if any.
fn report_since(ctx: &Ctx, last: f64, multi: bool) -> Option<String> {
    let entries: Vec<_> = log::load(&ctx.paths)
        .into_iter()
        .filter(|e| e.at > last && !e.backlog)
        .collect();
    if entries.is_empty() {
        return None;
    }
    let phrases = ctx.config.strs("wake.phrases");
    let options = ReportOptions {
        lang: ctx.lang(),
        intro: if ctx.lang() == "pl" { "Poczta." } else { "Mail." },
        names: REPORT_NAMES,
        multi_account: multi,
        wake_phrases: &phrases,
    };
    Some(report(&entries, &options))
}

pub async fn run(ctx: Arc<Ctx>, multi: bool) {
    let file = ctx.paths.state().join("mail").join("report.json");
    let mut state: Value = read_json(&file, json!({}));
    if state["last"].as_f64().is_none() {
        state["last"] = json!(now());
    }
    let _ = write_json(&file, &state);
    let mut digest_pending = false;
    loop {
        tokio::time::sleep(TICK).await;
        if digest_due(&ctx.config.strs("mail.digest_at"), &mut state) {
            digest_pending = true;
            let _ = write_json(&file, &state);
        }
        let wanted = ctx
            .pending
            .lock()
            .map(|pending| pending.report || !pending.texts.is_empty())
            .unwrap_or(false)
            || digest_pending;
        let quiet = inside(&ctx.config.str_or("mail.quiet_hours", ""), chrono::Local::now().time());
        if !wanted || quiet || user_busy(&ctx.paths) {
            continue;
        }
        // a short pause, in case the user is just starting to speak
        tokio::time::sleep(Duration::from_millis(1000 + rand::random::<u64>() % 1000)).await;
        if user_busy(&ctx.paths) {
            continue;
        }
        let Some((mut texts, want_report)) = take_pending(&ctx, digest_pending) else {
            continue;
        };
        digest_pending = false;
        if want_report {
            let last = state["last"].as_f64().unwrap_or(0.0);
            if let Some(text) = report_since(&ctx, last, multi) {
                texts.insert(0, text);
            }
            state["last"] = json!(now());
            let _ = write_json(&file, &state);
        }
        if !texts.is_empty() {
            let text = texts.join(" ");
            crate::state::set_last_voice(&ctx.paths, &text);
            crate::voice::speak::say(&ctx.paths, &text);
            ctx.log(&format!(
                "Powiedziano: {}",
                crate::text::truncate_chars(&text, LOGGED_CHARS)
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_hours_across_midnight() {
        let at = |text| NaiveTime::parse_from_str(text, "%H:%M").unwrap();
        assert!(inside("22:00-07:00", at("23:30")));
        assert!(inside("22:00-07:00", at("06:59")));
        assert!(!inside("22:00-07:00", at("12:00")));
        assert!(inside("08:00-22:00", at("12:00")));
        assert!(!inside("", at("12:00")));
    }
}
