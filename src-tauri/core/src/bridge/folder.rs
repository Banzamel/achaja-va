//! The shared folder of the bridge, laid out so several instances can write into it at once
//! without locks: every post is its own file written once, every instance writes only its own
//! heartbeat and its own read receipts. Writes go through a temporary file and a rename
//! (json::write_json), so a reader on another computer never sees half a file.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::{AppError, Result};
use crate::json::{now, read_json, write_json};

/// A name longer than this is cut: it becomes part of file names.
const NAME_CHARS: usize = 40;
/// The random tail of a post's id, so two posts in the same millisecond never collide.
const RANDOM_CHARS: usize = 6;
/// "*" in `to`: every other instance.
pub const EVERYONE: &str = "*";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Post {
    pub id: String,
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub reply_to: String,
    pub text: String,
    pub at: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Member {
    pub name: String,
    #[serde(default)]
    pub version: String,
    pub seen_at: f64,
}

/// A name safe in a file name on every system: letters, digits, '-' and '_' only.
pub fn safe_name(name: &str) -> String {
    let mut out = String::new();
    for x in name.trim().chars().take(NAME_CHARS) {
        if x.is_alphanumeric() || x == '-' || x == '_' {
            out.push(x);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

pub struct Folder {
    root: PathBuf,
}

impl Folder {
    pub fn new(root: &Path) -> Folder {
        Folder {
            root: root.to_path_buf(),
        }
    }

    fn posts_dir(&self) -> PathBuf {
        self.root.join("posts")
    }

    fn members_dir(&self) -> PathBuf {
        self.root.join("members")
    }

    fn receipts_file(&self, name: &str) -> PathBuf {
        self.root.join("read").join(format!("{name}.json"))
    }

    /// The folder must exist: an absent share (OneDrive not synced, a disconnected drive) is an
    /// error, never a reason to create a lonely local copy nobody else sees.
    pub fn check(&self) -> Result<()> {
        if self.root.as_os_str().is_empty() {
            return Err(AppError::msg("Nie ustawiono folderu mostu (bridge.folder)."));
        }
        if !self.root.is_dir() {
            return Err(AppError::msg(format!("Nie ma folderu mostu: {}", self.root.display())));
        }
        Ok(())
    }

    pub fn heartbeat(&self, name: &str, version: &str) -> Result<()> {
        let member = Member {
            name: name.to_string(),
            version: version.to_string(),
            seen_at: now(),
        };
        write_json(&self.members_dir().join(format!("{name}.json")), &member)
    }

    pub fn members(&self) -> Vec<Member> {
        json_files(&self.members_dir())
            .iter()
            .filter_map(|file| serde_json::from_value(read_json(file, Value::Null)).ok())
            .collect()
    }

    /// Writes a new post and returns it (with its id).
    pub fn post(&self, from: &str, to: &str, topic: &str, reply_to: &str, text: &str) -> Result<Post> {
        let at = now();
        let random: String = uuid::Uuid::new_v4()
            .simple()
            .to_string()
            .chars()
            .take(RANDOM_CHARS)
            .collect();
        let id = format!("{}-{from}-{random}", (at * 1000.0) as u64);
        let post = Post {
            id: id.clone(),
            from: from.to_string(),
            to: to.to_string(),
            topic: topic.to_string(),
            reply_to: reply_to.to_string(),
            text: text.to_string(),
            at,
        };
        write_json(&self.posts_dir().join(format!("{id}.json")), &post)?;
        Ok(post)
    }

    /// Every post, oldest first (ids start with the time in milliseconds).
    pub fn posts(&self) -> Vec<Post> {
        let mut posts: Vec<Post> = json_files(&self.posts_dir())
            .iter()
            .filter_map(|file| serde_json::from_value(read_json(file, Value::Null)).ok())
            .collect();
        // two posts in the same instant still come in one order: by id after the time
        posts.sort_by(|a, b| a.at.total_cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
        posts
    }

    /// post id -> when it was read, by this instance.
    pub fn receipts(&self, name: &str) -> Map<String, Value> {
        read_json::<Value>(&self.receipts_file(name), Value::Null)
            .as_object()
            .cloned()
            .unwrap_or_default()
    }

    pub fn mark_read(&self, name: &str, ids: &[String]) -> Result<()> {
        let mut receipts = self.receipts(name);
        for id in ids {
            receipts.insert(id.clone(), now().into());
        }
        write_json(&self.receipts_file(name), &receipts)
    }
}

/// The finished .json files of a folder (the .json.tmp of a write in progress is skipped).
fn json_files(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_safe_in_file_names() {
        assert_eq!(safe_name("Rafał / inFakt"), "Rafał_inFakt");
        assert_eq!(safe_name("  ../x  "), "x");
        assert_eq!(safe_name("a-b_c"), "a-b_c");
    }

    #[test]
    fn posts_members_and_receipts_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let folder = Folder::new(dir.path());
        assert!(folder.check().is_ok());
        folder.heartbeat("dom", "1.0").unwrap();
        let first = folder.post("dom", "praca", "jira", "", "Co z PRZ-1?").unwrap();
        // a later post has a later time, also on a coarse clock
        std::thread::sleep(std::time::Duration::from_millis(20));
        let second = folder.post("praca", "*", "", &first.id, "W toku").unwrap();
        assert_eq!(folder.members()[0].name, "dom");
        // compared by id and text: the time goes through JSON as a float and may come back a bit off
        let posts: Vec<(String, String)> = folder.posts().into_iter().map(|post| (post.id, post.text)).collect();
        assert_eq!(
            posts,
            vec![(first.id.clone(), first.text.clone()), (second.id, second.text)]
        );
        folder.mark_read("praca", &[first.id.clone()]).unwrap();
        assert!(folder.receipts("praca").contains_key(&first.id));
        assert!(folder.receipts("dom").is_empty());
    }

    #[test]
    fn a_missing_share_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Folder::new(&dir.path().join("nope")).check().is_err());
        assert!(Folder::new(Path::new("")).check().is_err());
    }
}
