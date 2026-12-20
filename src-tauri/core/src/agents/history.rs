//! Every conversation an agent has had, newest first (state\agents\history.json), so the user can
//! go back to any of them - not only the last one that sessions.json resumes.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{read_map, write_map};
use crate::json::now;
use crate::paths::Paths;
use crate::text::truncate_chars;

/// Older conversations are rarely wanted again; their Claude Code files stay until tidied.
const KEPT: usize = 20;
/// Enough of an order to recognise the conversation by it.
const PROMPT_CHARS: usize = 200;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Conversation {
    /// Claude Code's session id (`claude --resume <id>`).
    pub id: String,
    pub started: f64,
    pub last: f64,
    /// The order that started it and the latest one.
    pub first: String,
    pub latest: String,
    pub runs: u32,
}

fn file(paths: &Paths) -> std::path::PathBuf {
    paths.agents().join("history.json")
}

fn list_of(map: &Map<String, Value>, name: &str) -> Vec<Conversation> {
    map.get(name)
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_default()
}

pub fn load(paths: &Paths, name: &str) -> Vec<Conversation> {
    list_of(&read_map(&file(paths)), name)
}

/// One more order in conversation `id`: a new conversation goes on top, a known one moves there.
pub fn note(paths: &Paths, name: &str, id: &str, prompt: &str) {
    if id.is_empty() {
        return;
    }
    let mut map = read_map(&file(paths));
    let list = noted(list_of(&map, name), id, prompt, now());
    map.insert(name.to_string(), serde_json::to_value(list).unwrap_or(Value::Null));
    write_map(&file(paths), &map);
}

fn noted(mut list: Vec<Conversation>, id: &str, prompt: &str, at: f64) -> Vec<Conversation> {
    let prompt = truncate_chars(prompt.trim(), PROMPT_CHARS);
    let mut conversation = match list.iter().position(|known| known.id == id) {
        Some(i) => list.remove(i),
        None => Conversation {
            id: id.to_string(),
            started: at,
            first: prompt.clone(),
            ..Conversation::default()
        },
    };
    conversation.last = at;
    conversation.latest = prompt;
    conversation.runs += 1;
    list.insert(0, conversation);
    list.truncate(KEPT);
    list
}

/// A conversation of this agent by its id, or by its number in the list ("2" = the second newest).
pub fn find(paths: &Paths, name: &str, wanted: &str) -> Option<String> {
    let list = load(paths, name);
    if let Some(known) = list.iter().find(|conversation| conversation.id == wanted) {
        return Some(known.id.clone());
    }
    let number: usize = wanted.parse().ok()?;
    list.get(number.checked_sub(1)?)
        .map(|conversation| conversation.id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_and_a_known_one_moves_up() {
        let list = noted(Vec::new(), "a", "napraw logowanie", 1.0);
        let list = noted(list, "b", "dodaj eksport", 2.0);
        let list = noted(list, "a", "i jeszcze testy", 3.0);
        assert_eq!(list.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(
            (list[0].first.as_str(), list[0].latest.as_str(), list[0].runs),
            ("napraw logowanie", "i jeszcze testy", 2)
        );
    }

    #[test]
    fn found_by_id_or_number() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::at(dir.path(), dir.path());
        note(&paths, "sklep", "a", "pierwsza");
        note(&paths, "sklep", "b", "druga");
        assert_eq!(find(&paths, "sklep", "2").as_deref(), Some("a"));
        assert_eq!(find(&paths, "sklep", "b").as_deref(), Some("b"));
        assert_eq!(find(&paths, "sklep", "7"), None);
        assert_eq!(find(&paths, "inny", "1"), None);
    }
}
