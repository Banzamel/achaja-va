//! What the window shows of the bridge: a line of status only (nothing new, reading a post from
//! someone, read and up to date), never the posts themselves. Written by the watcher into
//! state\bridge.json, read by the window's `bridge_status`.

use serde::{Deserialize, Serialize};

use super::folder::Member;
use crate::paths::Paths;

const FILE: &str = "bridge.json";
/// A member whose heartbeat is older than this is not listed as present.
const PRESENT_SECS: f64 = 600.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Status {
    pub enabled: bool,
    pub name: String,
    /// Other instances seen in the last ten minutes.
    pub members: Vec<String>,
    pub unread: usize,
    pub reading: bool,
    pub reading_from: String,
    pub last_read_at: f64,
    /// The last time anything new arrived (a post for me).
    pub last_change_at: f64,
    pub error: String,
}

pub fn present(members: &[Member], me: &str, at: f64) -> Vec<String> {
    let mut names: Vec<String> = members
        .iter()
        .filter(|member| member.name != me && at - member.seen_at < PRESENT_SECS)
        .map(|member| member.name.clone())
        .collect();
    names.sort();
    names
}

pub fn read(paths: &Paths) -> Status {
    let value = crate::state::read(paths, FILE);
    serde_json::from_value(value).unwrap_or_default()
}

pub fn write(paths: &Paths, status: &Status) {
    if let Ok(value) = serde_json::to_value(status) {
        crate::state::write(paths, FILE, &value);
    }
}

/// The status as the window gets it: enabled follows config.json at once, before the watcher
/// notices (switched off, or never started).
pub fn current(paths: &Paths) -> Status {
    let settings = super::settings(&crate::config::load_or_default(paths));
    let mut status = read(paths);
    status.enabled = settings.enabled;
    if status.name.is_empty() {
        status.name = settings.name;
    }
    if !settings.enabled {
        status.reading = false;
    }
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn present_members_are_recent_and_not_me() {
        let member = |name: &str, seen_at: f64| Member {
            name: name.into(),
            version: String::new(),
            seen_at,
        };
        let members = [member("dom", 1000.0), member("praca", 990.0), member("stary", 10.0)];
        assert_eq!(present(&members, "dom", 1000.0), ["praca"]);
    }

    #[test]
    fn writes_and_reads_the_state_file() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        std::fs::create_dir_all(paths.state()).unwrap();
        let status = Status {
            enabled: true,
            name: "dom".into(),
            unread: 2,
            ..Status::default()
        };
        write(&paths, &status);
        assert_eq!(read(&paths), status);
    }
}
