//! The user's task board (store.rs) as the voice session's tool `achaja tasks`: list it, add a
//! task, set how far along one is, move it to a column, remove it. The window's Tasks view edits
//! the same file.

pub mod store;

use clap::Subcommand;

use crate::error::{AppError, Result};
use crate::paths::Paths;
use store::Task;

#[derive(Debug, Subcommand)]
pub enum TasksCmd {
    /// Tablica zadan: do zrobienia, w toku, zrobione
    List,
    /// Nowe zadanie (do zrobienia)
    Add {
        #[arg(long, default_value = "")]
        note: String,
        title: Vec<String>,
    },
    /// Stopien realizacji w procentach: set <numer|czesc tytulu> <0-100>
    Set {
        task: String,
        percent: u8,
    },
    /// Przenies: move <numer|czesc tytulu> todo|doing|done
    Move {
        task: String,
        column: String,
    },
    /// Zrobione (100%)
    Done {
        task: String,
    },
    Remove {
        task: String,
    },
}

fn column_name(column: &str) -> &str {
    match column {
        store::DOING => "w toku",
        store::DONE => "zrobione",
        _ => "do zrobienia",
    }
}

fn line(task: &Task) -> String {
    let note = if task.note.is_empty() {
        String::new()
    } else {
        format!(" | {}", task.note)
    };
    format!("[{}] {} - {}%{note}", task.id, task.title, task.progress)
}

fn pick(paths: &Paths, what: &str) -> Result<Task> {
    store::find(&store::load(paths), what).ok_or_else(|| {
        AppError::msg(format!(
            "Nie ma jednego zadania \"{what}\" - podaj numer z `achaja tasks list`."
        ))
    })
}

fn change(paths: &Paths, what: &str, edit: impl FnOnce(&mut Task)) -> Result<i32> {
    let mut task = pick(paths, what)?;
    edit(&mut task);
    let task = store::update(paths, task)?;
    println!("{} ({})", line(&task), column_name(&task.column));
    Ok(0)
}

fn list(paths: &Paths) {
    let board = store::load(paths);
    if board.tasks.is_empty() {
        println!("Tablica zadan jest pusta.");
    }
    for column in store::COLUMNS {
        let tasks: Vec<&Task> = board.tasks.iter().filter(|task| task.column == *column).collect();
        if tasks.is_empty() {
            continue;
        }
        println!("{}:", column_name(column).to_uppercase());
        for task in tasks {
            println!("  {}", line(task));
        }
    }
}

pub fn cli(paths: &Paths, command: TasksCmd) -> Result<i32> {
    match command {
        TasksCmd::List => list(paths),
        TasksCmd::Add { note, title } => {
            let task = store::add(paths, &title.join(" "), &note)?;
            println!("Dodano: {}", line(&task));
        }
        TasksCmd::Set { task, percent } => return change(paths, &task, |task| task.progress = percent),
        TasksCmd::Move { task, column } => {
            if !store::COLUMNS.contains(&column.as_str()) {
                return Err(AppError::msg("Kolumna: todo, doing albo done."));
            }
            return change(paths, &task, |task| task.column = column);
        }
        TasksCmd::Done { task } => return change(paths, &task, |task| task.column = store::DONE.to_string()),
        TasksCmd::Remove { task } => {
            let task = pick(paths, &task)?;
            store::remove(paths, task.id)?;
            println!("Usunieto: {}", task.title);
        }
    }
    Ok(0)
}
