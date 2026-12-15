//! My Jira on the Tasks board: every issue assigned to me, mentioning me or that I report or watch,
//! with its status (the board's columns), people and Confluence pages. Read through the Atlassian
//! connector every news.board_minutes, kept in state\jira_board.json. Jira is changed only by what
//! the user does on the board (write.rs).

mod edits;
mod fetch;
mod links;
mod model;
mod store;
mod sync;
mod view;
mod write;

pub use model::Page;
pub(super) use model::{strength, Board, Issue, DONE, INVOLVED};
pub(super) use store::load;
#[cfg(test)]
pub(super) use store::save;
pub use sync::run;
pub use view::{view, BoardView};
pub use write::{change, Change};

/// "Synchronize" in the Tasks section: the board is read at the next tick of the news loop.
pub const REFRESH: &str = "jira_board_refresh.json";
