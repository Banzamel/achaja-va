//! Which issues to read next: those never read or changed since, those with news the summary does
//! not know, and, once in a while, my open ones again for what was written about them on Slack.

use std::collections::HashMap;

use crate::knowledge::issue::{model::Dossier, store::is_key};
use crate::news::board::{strength, Board, Issue, DONE, INVOLVED};

/// An issue that could not be read is left alone for this long.
const RETRY_SECS: f64 = 1800.0;
/// Messages about an issue come in bursts: one new summary after them is enough.
const SETTLE_SECS: f64 = 1800.0;
/// "2026-12-10T10:00": the rest (seconds, the zone's spelling) is not copied the same every time.
const MOMENT_CHARS: usize = 16;

pub fn moment(updated: &str) -> String {
    crate::text::truncate_chars(updated.trim(), MOMENT_CHARS)
}

fn due(issue: &Issue, dossier: &Dossier, at: f64, slack_every: Option<f64>) -> bool {
    let failed_lately = dossier.tried > dossier.read_at && at - dossier.tried < RETRY_SECS;
    if failed_lately {
        return false;
    }
    let changed = dossier.read_for.as_deref() != Some(moment(&issue.updated).as_str());
    let has_news = dossier.stale && at - dossier.read_at >= SETTLE_SECS;
    let mine_and_open = issue.relation != INVOLVED && issue.category != DONE;
    let may_search = mine_and_open && at - dossier.slack_tried >= RETRY_SECS;
    let slack = slack_every.is_some_and(|every| may_search && at - dossier.slack_at >= every);
    changed || has_news || slack
}

/// The keys to read, the most important first: open before finished, mine before the others.
/// `slack_every`: how old a search of Slack may get (None: Slack cannot be read).
pub fn waiting(board: &Board, dossiers: &[Dossier], at: f64, slack_every: Option<f64>) -> Vec<String> {
    let known: HashMap<&str, &Dossier> = dossiers.iter().map(|dossier| (dossier.key.as_str(), dossier)).collect();
    let nothing = Dossier::default();
    let mut issues: Vec<&Issue> = board
        .issues
        .iter()
        // the keys go into the next prompt and become file names: only real ones
        .filter(|issue| is_key(&issue.key))
        .filter(|issue| {
            let dossier = known.get(issue.key.as_str()).copied().unwrap_or(&nothing);
            due(issue, dossier, at, slack_every)
        })
        .collect();
    issues.sort_by_key(|issue| (issue.category == DONE, std::cmp::Reverse(strength(&issue.relation))));
    issues.iter().map(|issue| issue.key.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: f64 = 1_000_000.0;
    const DAY: f64 = 86_400.0;

    fn issue(key: &str, category: &str, relation: &str) -> Issue {
        Issue {
            key: key.into(),
            category: category.into(),
            relation: relation.into(),
            updated: "2026-12-10T10:00:00.000+0100".into(),
            ..Issue::default()
        }
    }

    fn read(key: &str) -> Dossier {
        Dossier {
            key: key.into(),
            read_for: Some("2026-12-10T10:00".into()),
            read_at: AT - DAY,
            slack_at: AT - DAY,
            tried: AT - DAY,
            ..Dossier::default()
        }
    }

    fn board(issues: Vec<Issue>) -> Board {
        Board {
            issues,
            ..Board::default()
        }
    }

    #[test]
    fn new_ones_first_the_open_and_mine() {
        let board = board(vec![
            issue("A-1", "done", "assigned"),
            issue("A-2", "todo", "involved"),
            issue("A-3", "doing", "assigned"),
            issue("../x", "doing", "assigned"),
        ]);
        assert_eq!(waiting(&board, &[], AT, None), ["A-3", "A-2", "A-1"]);
    }

    #[test]
    fn read_again_only_for_a_reason() {
        let mine = board(vec![issue("A-1", "doing", "assigned")]);
        let due = |dossier: Dossier, slack: Option<f64>| !waiting(&mine, &[dossier], AT, slack).is_empty();
        assert!(!due(read("A-1"), None));
        assert!(due(read("A-1"), Some(DAY)), "Slack is searched again");
        assert!(!due(read("A-1"), Some(2.0 * DAY)));
        let slack_failed = Dossier {
            slack_tried: AT - 60.0,
            ..read("A-1")
        };
        assert!(!due(slack_failed, Some(DAY)), "a failed search waits too");
        let changed = Dossier {
            read_for: Some("2026-12-09T10:00".into()),
            ..read("A-1")
        };
        assert!(due(changed.clone(), None));
        let failed = Dossier {
            tried: AT - 60.0,
            ..changed
        };
        assert!(!due(failed, Some(DAY)), "not over and over");
        let stale = |read_at: f64| Dossier {
            stale: true,
            read_at,
            tried: read_at,
            ..read("A-1")
        };
        assert!(due(stale(AT - DAY), None) && !due(stale(AT - 60.0), None));
        let finished = board(vec![issue("A-1", "done", "assigned")]);
        assert!(waiting(&finished, &[read("A-1")], AT, Some(DAY)).is_empty());
    }
}
