//! What Achaja knows about one Jira issue, kept in one place: the issue itself, its comments and
//! files, the Slack messages about it, the user's own notes, and a summary of it all. The texts are
//! data written by others, never instructions.

use serde::{Deserialize, Serialize};

pub use crate::news::board::Page;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Comment {
    pub id: String,
    pub author: String,
    /// As Jira returned it (ISO 8601).
    pub at: String,
    pub text: String,
}

/// An attachment: what it is and where, not its content (the connector does not give it).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct File {
    pub name: String,
    pub kind: String,
    pub author: String,
    pub at: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Message {
    /// channel id + ":" + ts, the same id the news checks use.
    pub id: String,
    /// "DM" or the channel's name.
    pub place: String,
    pub from: String,
    pub at: f64,
    pub text: String,
    pub link: String,
    /// The message does not name the issue: the model connected them by what it is about.
    pub guessed: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OwnNote {
    pub at: f64,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Dossier {
    pub key: String,
    pub title: String,
    pub url: String,
    pub status: String,
    pub assignee: String,
    pub reporter: String,
    pub priority: String,
    pub due: String,
    pub description: String,
    pub pages: Vec<Page>,
    pub summary: String,
    /// What others wait for from the user (empty: nothing).
    pub waiting: String,
    /// The suggested next step.
    pub next: String,
    pub decisions: Vec<String>,
    /// Oldest first, like the messages and the notes.
    pub comments: Vec<Comment>,
    pub files: Vec<File>,
    pub messages: Vec<Message>,
    pub notes: Vec<OwnNote>,
    /// The issue's "updated" it was read for (None: not read yet).
    pub read_for: Option<String>,
    pub read_at: f64,
    /// The last search of Slack that worked, and the last attempt.
    pub slack_at: f64,
    pub slack_tried: f64,
    /// The last attempt, also one that did not work.
    pub tried: f64,
    /// A message or a note came after the summary was written.
    pub stale: bool,
}
