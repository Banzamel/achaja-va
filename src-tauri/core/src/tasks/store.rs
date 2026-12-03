//! The task board in state\tasks.json: the user's main tasks in three columns (to do, in
//! progress, done): the column is the task's state. The window and the voice session
//! (`achaja tasks`) edit the same file, so every change reads it fresh and writes it whole.

use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};
use crate::json::{now, read_json, write_json};
use crate::paths::Paths;

pub const TODO: &str = "todo";
pub const DOING: &str = "doing";
pub const DONE: &str = "done";
pub const COLUMNS: &[&str] = &[TODO, DOING, DONE];

const FILE: &str = "tasks.json";
const TITLE_CHARS: usize = 200;
const NOTE_CHARS: usize = 2000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    pub id: u64,
    pub title: String,
    #[serde(default)]
    pub note: String,
    pub column: String,
    #[serde(default)]
    pub created: f64,
    #[serde(default)]
    pub updated: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default = "one")]
    pub next_id: u64,
}

fn one() -> u64 {
    1
}

impl Default for Board {
    fn default() -> Self {
        Board {
            tasks: Vec::new(),
            next_id: 1,
        }
    }
}

pub fn load(paths: &Paths) -> Board {
    read_json(&paths.state_file(FILE), Board::default())
}

pub fn save(paths: &Paths, board: &Board) -> Result<()> {
    write_json(&paths.state_file(FILE), board)
}

/// An unknown column (a hand-edited file) puts the task back into "to do".
pub fn settle(task: &mut Task) {
    if !COLUMNS.contains(&task.column.as_str()) {
        task.column = TODO.to_string();
    }
}

fn clip(text: &str, limit: usize) -> String {
    crate::text::truncate_chars(text.trim(), limit)
}

pub fn add(paths: &Paths, title: &str, note: &str) -> Result<Task> {
    let title = clip(title, TITLE_CHARS);
    if title.is_empty() {
        return Err(AppError::msg("Zadanie bez tytulu."));
    }
    let mut board = load(paths);
    let at = now();
    let task = Task {
        id: board.next_id,
        title,
        note: clip(note, NOTE_CHARS),
        column: TODO.to_string(),
        created: at,
        updated: at,
    };
    board.next_id += 1;
    board.tasks.push(task.clone());
    save(paths, &board)?;
    Ok(task)
}

/// Writes the window's edit of one task (title, note, column).
pub fn update(paths: &Paths, mut changed: Task) -> Result<Task> {
    let mut board = load(paths);
    let Some(task) = board.tasks.iter_mut().find(|task| task.id == changed.id) else {
        return Err(AppError::msg(format!("Nie ma zadania {}.", changed.id)));
    };
    changed.title = clip(&changed.title, TITLE_CHARS);
    if changed.title.is_empty() {
        changed.title = task.title.clone();
    }
    changed.note = clip(&changed.note, NOTE_CHARS);
    changed.created = task.created;
    changed.updated = now();
    settle(&mut changed);
    *task = changed.clone();
    save(paths, &board)?;
    Ok(changed)
}

pub fn remove(paths: &Paths, id: u64) -> Result<bool> {
    let mut board = load(paths);
    let before = board.tasks.len();
    board.tasks.retain(|task| task.id != id);
    let removed = board.tasks.len() != before;
    if removed {
        save(paths, &board)?;
    }
    Ok(removed)
}

/// The task by number, or the only one whose title contains the words (case ignored).
pub fn find(board: &Board, what: &str) -> Option<Task> {
    if let Ok(id) = what.trim().parse::<u64>() {
        return board.tasks.iter().find(|task| task.id == id).cloned();
    }
    let words = what.trim().to_lowercase();
    let mut hits = board
        .tasks
        .iter()
        .filter(|task| task.title.to_lowercase().contains(&words));
    let first = hits.next()?;
    hits.next().is_none().then(|| first.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(id: u64, title: &str, column: &str) -> Task {
        Task {
            id,
            title: title.into(),
            note: String::new(),
            column: column.into(),
            created: 0.0,
            updated: 0.0,
        }
    }

    #[test]
    fn unknown_columns_go_back_to_todo() {
        let mut unknown = task(1, "Raport", "later");
        settle(&mut unknown);
        assert_eq!(unknown.column, TODO);
        let mut doing = task(1, "Raport", DOING);
        settle(&mut doing);
        assert_eq!(doing.column, DOING);
    }

    #[test]
    fn old_files_with_progress_still_load() {
        let board: Board = serde_json::from_str(
            r#"{"tasks": [{"id": 1, "title": "Raport", "column": "done", "progress": 100}], "next_id": 2}"#,
        )
        .unwrap();
        assert_eq!(board.tasks[0].column, DONE);
    }

    #[test]
    fn finds_by_number_or_unique_words() {
        let board = Board {
            tasks: vec![task(1, "Raport", TODO), task(2, "Raport kwartalny", TODO)],
            next_id: 3,
        };
        assert_eq!(find(&board, "2").map(|task| task.id), Some(2));
        assert_eq!(find(&board, "kwartal").map(|task| task.id), Some(2));
        assert!(find(&board, "raport").is_none());
    }
}
