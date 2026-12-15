//! When the board is read: every news.board_minutes in the working hours, or at once when asked from
//! the Tasks section. Most readings are short (what changed); a full one every two hours, after a
//! longer break and on request, drops what no longer concerns me.

use super::model::Board;
use super::{fetch, links, store, REFRESH};
use crate::config::Config;
use crate::json::now;
use crate::news::{check, progress, rounds, Settings};
use crate::paths::Paths;

const FULL_EVERY: f64 = 2.0 * 3600.0;
/// A change made while the last reading ran must not fall between two readings.
const OVERLAP_MINUTES: f64 = 5.0;
/// The news loop ticks every minute, sometimes a few seconds early.
const TICK_SLACK_SECS: f64 = 5.0;

/// How much a reading asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Span {
    Everything,
    /// What changed in that many minutes.
    Minutes(u64),
}

/// The reading due at `at`, if any; `asked`: when the window asked for one.
fn due(settings: &Settings, board: &Board, at: f64, asked: f64, working: bool) -> Option<Span> {
    if asked > board.tried {
        return Some(Span::Everything);
    }
    if !working || at - board.tried + TICK_SLACK_SECS < settings.board_every {
        return None;
    }
    if at - board.full + TICK_SLACK_SECS >= FULL_EVERY {
        return Some(Span::Everything);
    }
    let minutes = ((at - board.synced) / 60.0 + OVERLAP_MINUTES).ceil();
    Some(Span::Minutes(minutes as u64))
}

/// One reading taken into `board`; false when Jira could not be read.
fn read(paths: &Paths, settings: &Settings, board: &mut Board, span: Span, started: f64) -> bool {
    let minutes = match span {
        Span::Everything => None,
        Span::Minutes(minutes) => Some(minutes),
    };
    let asked = links::queue(board);
    let answer = fetch::fetch(paths, settings, board, minutes, &asked);
    let connected = answer
        .as_ref()
        .is_some_and(|answer| answer.statuses.get("atlassian").map(String::as_str) == Some("connected"));
    let Some(found) = answer.and_then(|answer| answer.found).filter(|_| connected) else {
        return false;
    };
    if !found.cloud_id.is_empty() {
        board.cloud_id = found.cloud_id;
    }
    if !found.site.is_empty() {
        board.site = found.site;
    }
    // before the merge: an issue that changed meanwhile is looked up again
    links::take(board, &asked, &found.pages);
    store::merge(board, found.reading);
    board.synced = started;
    if span == Span::Everything {
        board.full = started;
    }
    true
}

/// Reads the board when it is due.
pub fn run(paths: &Paths, config: &Config) {
    let settings = crate::news::settings(config);
    let mut board = store::load(paths);
    let started = now();
    let working = check::working(&settings, chrono::Local::now());
    let Some(span) = due(&settings, &board, started, crate::state::at(paths, REFRESH), working) else {
        return;
    };
    if !settings.jira || !rounds::worth_asking(paths, "atlassian") {
        return;
    }
    progress::board(paths);
    let result = if read(paths, &settings, &mut board, span, started) {
        format!("zadan {}", board.issues.len())
    } else {
        "bez odczytu".to_string()
    };
    board.tried = started;
    check::log(paths, &format!("Tablica Jiry ({span:?}): {result}."));
    if let Err(error) = store::save(paths, &board) {
        check::log(paths, &format!("Tablica Jiry: zapis nieudany ({error})."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn short_readings_between_full_ones() {
        let settings = crate::news::settings(&Config::new(json!({})));
        let at = 100_000.0;
        let mut board = Board {
            tried: at - 600.0,
            synced: at - 600.0,
            full: at - 600.0,
            ..Board::default()
        };
        assert_eq!(due(&settings, &board, at, 0.0, true), Some(Span::Minutes(15)));
        assert_eq!(due(&settings, &board, at, 0.0, false), None, "outside working hours");
        assert_eq!(
            due(&settings, &board, at, at - 1.0, false),
            Some(Span::Everything),
            "asked from the window"
        );
        assert_eq!(due(&settings, &board, at - 120.0, 0.0, true), None, "too early");
        board.full = at - FULL_EVERY;
        assert_eq!(due(&settings, &board, at, 0.0, true), Some(Span::Everything));
    }
}
