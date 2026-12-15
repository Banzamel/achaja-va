//! How far the synchronization of my Jira is, for the window's progress bar: first the board (one
//! reading, its length is not known), then the knowledge about each issue, counted.
//! state\jira_sync.json, written by the news loop only.

use serde::{Deserialize, Serialize};

use crate::json::{now, read_json, write_json};
use crate::paths::Paths;

const FILE: &str = "jira_sync.json";
pub const BOARD: &str = "board";
pub const ISSUES: &str = "issues";
/// A step untouched for this long belongs to a process that is gone.
const STEP_SECS: f64 = 900.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    /// board | issues | empty: nothing is being read.
    pub phase: String,
    pub done: usize,
    pub total: usize,
    /// The issues being read now.
    pub current: Vec<String>,
    pub at: f64,
    /// When there was last nothing more to read.
    pub finished: f64,
}

pub fn load(paths: &Paths) -> Progress {
    read_json(&paths.state_file(FILE), Progress::default())
}

fn save(paths: &Paths, mut progress: Progress) {
    progress.at = now();
    let _ = write_json(&paths.state_file(FILE), &progress);
}

pub fn board(paths: &Paths) {
    let mut progress = load(paths);
    progress.phase = BOARD.into();
    progress.current = Vec::new();
    save(paths, progress);
}

/// These issues are being read; `left`: how many wait, these included.
pub fn issues(paths: &Paths, current: &[String], left: usize) {
    let mut progress = load(paths);
    progress.phase = ISSUES.into();
    progress.current = current.to_vec();
    progress.total = progress.done + left;
    save(paths, progress);
}

/// `count` more issues are done (read, or given up for now).
pub fn advance(paths: &Paths, count: usize) {
    let mut progress = load(paths);
    progress.done += count;
    save(paths, progress);
}

/// Nothing is being read now, but there may be more later: the count is kept.
pub fn pause(paths: &Paths) {
    let mut progress = load(paths);
    if !progress.phase.is_empty() {
        progress.phase = String::new();
        progress.current = Vec::new();
        save(paths, progress);
    }
}

/// Everything is read.
pub fn finish(paths: &Paths) {
    let progress = Progress {
        finished: now(),
        ..Progress::default()
    };
    save(paths, progress);
}

/// The step for the window; None when nothing is being read.
pub fn shown(paths: &Paths) -> Option<Progress> {
    let progress = load(paths);
    (!progress.phase.is_empty() && now() - progress.at < STEP_SECS).then_some(progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_through_batches_and_ends() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        assert!(shown(&paths).is_none());
        board(&paths);
        assert_eq!(shown(&paths).unwrap().phase, BOARD);
        issues(&paths, &["A-1".into(), "A-2".into()], 5);
        advance(&paths, 2);
        // one more issue changed meanwhile
        issues(&paths, &["A-3".into()], 4);
        let step = shown(&paths).unwrap();
        assert_eq!((step.done, step.total, step.current.len()), (2, 6, 1));
        pause(&paths);
        assert!(shown(&paths).is_none());
        assert_eq!(load(&paths).done, 2);
        finish(&paths);
        assert!(load(&paths).finished > 0.0 && load(&paths).done == 0);
    }
}
