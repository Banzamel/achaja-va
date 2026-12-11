//! The board's file and how a reading changes it: a full one replaces the issues, a short one (only
//! what changed) is merged in. A search that failed never takes issues off the board.

use super::model::{category, relation, strength, Board, Issue, Status};
use crate::error::Result;
use crate::json::{read_json, write_json};
use crate::paths::Paths;

const FILE: &str = "jira_board.json";

/// A reading's issues and statuses; `failed` names the relations whose search did not work.
#[derive(Debug, Default)]
pub struct Reading {
    pub full: bool,
    pub failed: Vec<String>,
    pub issues: Vec<Issue>,
    pub statuses: Vec<Status>,
}

pub fn load(paths: &Paths) -> Board {
    read_json(&paths.state_file(FILE), Board::default())
}

pub fn save(paths: &Paths, board: &Board) -> Result<()> {
    write_json(&paths.state_file(FILE), board)
}

fn add_status(statuses: &mut Vec<Status>, name: &str, kind: &str) {
    let name = name.trim();
    let known = statuses
        .iter()
        .any(|status| status.name.to_lowercase() == name.to_lowercase());
    if !name.is_empty() && !known {
        statuses.push(Status {
            name: name.to_string(),
            category: category(kind).to_string(),
        });
    }
}

/// One row per issue, with the strongest relation it was found by.
fn unique(found: Vec<Issue>) -> Vec<Issue> {
    let mut out: Vec<Issue> = Vec::new();
    for mut issue in found.into_iter().filter(|issue| !issue.key.is_empty()) {
        issue.category = category(&issue.category).to_string();
        issue.relation = relation(&issue.relation).to_string();
        match out.iter_mut().find(|known| known.key == issue.key) {
            Some(known) if strength(&issue.relation) > strength(&known.relation) => *known = issue,
            Some(_) => {}
            None => out.push(issue),
        }
    }
    out
}

/// What the board knew about an issue and this reading does not say.
fn carry_over(issue: &mut Issue, old: &Issue, failed: &[String]) {
    issue.pages = old.pages.clone();
    issue.pages_for = old.pages_for.clone();
    // the search that knew a stronger relation failed this time
    if failed.contains(&old.relation) && strength(&old.relation) > strength(&issue.relation) {
        issue.relation = old.relation.clone();
    }
}

fn merged_statuses(board: &Board, reading: &Reading) -> Vec<Status> {
    let mut statuses = Vec::new();
    for status in &reading.statuses {
        add_status(&mut statuses, &status.name, &status.category);
    }
    // a full reading that listed the statuses forgets the old ones
    if !reading.full || reading.statuses.is_empty() {
        for status in &board.statuses {
            add_status(&mut statuses, &status.name, &status.category);
        }
    }
    statuses
}

pub fn merge(board: &mut Board, reading: Reading) {
    let mut statuses = merged_statuses(board, &reading);
    let mut issues = unique(reading.issues);
    for old in std::mem::take(&mut board.issues) {
        match issues.iter_mut().find(|issue| issue.key == old.key) {
            Some(issue) => carry_over(issue, &old, &reading.failed),
            None if !reading.full || reading.failed.contains(&old.relation) => issues.push(old),
            None => {}
        }
    }
    for issue in &issues {
        add_status(&mut statuses, &issue.status, &issue.category);
    }
    board.issues = issues;
    board.statuses = statuses;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue(key: &str, status: &str, kind: &str, relation: &str) -> Issue {
        Issue {
            key: key.into(),
            status: status.into(),
            category: kind.into(),
            relation: relation.into(),
            ..Issue::default()
        }
    }

    fn keys(board: &Board) -> Vec<&str> {
        board.issues.iter().map(|issue| issue.key.as_str()).collect()
    }

    fn reading(full: bool, failed: &[&str], issues: Vec<Issue>) -> Reading {
        Reading {
            full,
            failed: failed.iter().map(|x| x.to_string()).collect(),
            issues,
            statuses: Vec::new(),
        }
    }

    #[test]
    fn a_short_reading_adds_and_a_full_one_replaces() {
        let mut board = Board::default();
        let first = vec![
            issue("A-1", "To Do", "new", "assigned"),
            issue("A-2", "Done", "done", "involved"),
        ];
        merge(&mut board, reading(true, &[], first));
        let changed = || vec![issue("A-1", "Review", "indeterminate", "assigned")];
        merge(&mut board, reading(false, &[], changed()));
        assert_eq!(keys(&board), ["A-1", "A-2"]);
        assert_eq!(board.issues[0].category, "doing");
        let names: Vec<&str> = board.statuses.iter().map(|status| status.name.as_str()).collect();
        assert_eq!(names, ["To Do", "Done", "Review"]);

        merge(&mut board, reading(true, &[], changed()));
        assert_eq!(keys(&board), ["A-1"]);
    }

    #[test]
    fn a_failed_search_takes_nothing_off() {
        let mut board = Board::default();
        let first = vec![
            issue("A-1", "To Do", "todo", "mentioned"),
            issue("A-2", "To Do", "todo", "mentioned"),
        ];
        merge(&mut board, reading(true, &[], first));
        let second = vec![issue("A-2", "To Do", "todo", "involved")];
        merge(&mut board, reading(true, &["mentioned"], second));
        assert_eq!(keys(&board), ["A-2", "A-1"]);
        assert_eq!(board.issues[0].relation, "mentioned");
    }

    #[test]
    fn the_strongest_relation_wins() {
        let found = vec![
            issue("A-1", "To Do", "todo", "involved"),
            issue("A-1", "To Do", "todo", "assigned"),
            issue("A-1", "To Do", "todo", "mentioned"),
        ];
        let unique = unique(found);
        assert_eq!((unique.len(), unique[0].relation.as_str()), (1, "assigned"));
    }
}
