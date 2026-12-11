//! Changes made from the window that the saved board does not know yet. The board's own file belongs
//! to the news process, so they are kept beside it (state\jira_edits.json) and shown over the board
//! until a reading started after them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::model::Board;
use crate::error::Result;
use crate::json::{read_json, write_json};
use crate::paths::Paths;

const FILE: &str = "jira_edits.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Edit {
    pub at: f64,
    pub status: Option<String>,
    pub title: Option<String>,
    pub due: Option<String>,
}

pub type Edits = BTreeMap<String, Edit>;

pub fn load(paths: &Paths) -> Edits {
    read_json(&paths.state_file(FILE), Edits::new())
}

/// Adds an edit of `key`; the ones the board already shows are dropped.
pub fn add(paths: &Paths, board: &Board, key: &str, edit: Edit) -> Result<()> {
    let mut edits = load(paths);
    edits.retain(|_, old| old.at > board.synced);
    let kept = edits.entry(key.to_string()).or_default();
    kept.at = edit.at;
    kept.status = edit.status.or(kept.status.take());
    kept.title = edit.title.or(kept.title.take());
    kept.due = edit.due.or(kept.due.take());
    write_json(&paths.state_file(FILE), &edits)
}

/// Shows the edits newer than the board's last reading.
pub fn apply(board: &mut Board, edits: &Edits) {
    let statuses = board.statuses.clone();
    for issue in &mut board.issues {
        let Some(edit) = edits.get(&issue.key).filter(|edit| edit.at > board.synced) else {
            continue;
        };
        if let Some(status) = &edit.status {
            issue.status = status.clone();
            if let Some(known) = statuses.iter().find(|known| known.name == *status) {
                issue.category = known.category.clone();
            }
        }
        if let Some(title) = &edit.title {
            issue.title = title.clone();
        }
        if let Some(due) = &edit.due {
            issue.due = due.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::{Issue, Status};
    use super::*;

    #[test]
    fn shown_until_the_next_reading() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        let mut board = Board {
            synced: 10.0,
            statuses: vec![Status {
                name: "Done".into(),
                category: "done".into(),
            }],
            issues: vec![Issue {
                key: "A-1".into(),
                status: "To Do".into(),
                ..Issue::default()
            }],
            ..Board::default()
        };
        let moved = Edit {
            at: 11.0,
            status: Some("Done".into()),
            ..Edit::default()
        };
        add(&paths, &board, "A-1", moved).unwrap();
        let renamed = Edit {
            at: 12.0,
            title: Some("Nowy".into()),
            ..Edit::default()
        };
        add(&paths, &board, "A-1", renamed).unwrap();

        let mut later = board.clone();
        later.synced = 13.0;
        apply(&mut later, &load(&paths));
        assert_eq!(later.issues[0].status, "To Do", "a later reading knows better");

        apply(&mut board, &load(&paths));
        let issue = &board.issues[0];
        assert_eq!(
            (issue.status.as_str(), issue.category.as_str(), issue.title.as_str()),
            ("Done", "done", "Nowy")
        );
    }
}
