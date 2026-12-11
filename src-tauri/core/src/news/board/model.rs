//! What the Jira board is made of: issues, the statuses they are in (columns) and Confluence pages.

use serde::{Deserialize, Serialize};

pub const TODO: &str = "todo";
pub const DOING: &str = "doing";
pub const DONE: &str = "done";

pub const ASSIGNED: &str = "assigned";
pub const MENTIONED: &str = "mentioned";
pub const INVOLVED: &str = "involved";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Page {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Issue {
    pub key: String,
    pub title: String,
    pub status: String,
    /// todo | doing | done: Jira's status category.
    pub category: String,
    /// assigned | mentioned | involved (I report or watch it): the strongest one.
    pub relation: String,
    pub assignee: String,
    pub reporter: String,
    pub priority: String,
    pub due: String,
    pub updated: String,
    pub pages: Vec<Page>,
    /// The "updated" its Confluence pages were looked up for (None: not yet).
    pub pages_for: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Status {
    pub name: String,
    pub category: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Board {
    pub cloud_id: String,
    pub site: String,
    /// The last attempt, the last answer, the last reading of everything.
    pub tried: f64,
    pub synced: f64,
    pub full: f64,
    pub statuses: Vec<Status>,
    pub issues: Vec<Issue>,
}

/// Jira's own names of a category count too ("new", "indeterminate").
pub fn category(text: &str) -> &'static str {
    match text.trim().to_lowercase().as_str() {
        "done" => DONE,
        "doing" | "indeterminate" | "in progress" => DOING,
        _ => TODO,
    }
}

pub fn relation(text: &str) -> &'static str {
    match text {
        ASSIGNED => ASSIGNED,
        MENTIONED => MENTIONED,
        _ => INVOLVED,
    }
}

/// How strong a relation is: an issue found by several searches keeps the strongest.
pub fn strength(relation: &str) -> u8 {
    match relation {
        ASSIGNED => 2,
        MENTIONED => 1,
        _ => 0,
    }
}
